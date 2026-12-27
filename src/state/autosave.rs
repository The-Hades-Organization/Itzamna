//! Delayed autosave.
//!
//! The delay exists because an editing session produces many changes per second
//! (every step of a slider is one). Saving on each would flood the server; saving
//! only at the end would lose work.

use std::collections::HashMap;
use std::sync::Arc;

use futures_util::lock::Mutex;
use leptos::prelude::*;
use pb_model::Document;

use super::editor::{EditorState, SaveState};
use super::local::{self, Kept};
use crate::api::ApiError;
use crate::api::account::Viewer;
use crate::api::documents::{
    Saved, delete_document, recover_document, save_document, save_new_document,
};

/// How long the page has to stay unchanged before it is saved.
#[cfg(feature = "hydrate")]
const DELAY: std::time::Duration = std::time::Duration::from_millis(1200);

/// A page with changes the server does not have, under its id.
type Unsaved = (String, Document);

/// The pages waiting to be saved, at most one version of each.
///
/// The id travels with the document: by the time a save runs, another page may
/// be the open one.
#[derive(Default)]
struct Queue(Vec<Unsaved>);

impl Queue {
    /// Adds a page, replacing an older version of it.
    fn put(&mut self, id: String, doc: Document) {
        match self.0.iter_mut().find(|(other, _)| *other == id) {
            Some((_, waiting)) => *waiting = doc,
            None => self.0.push((id, doc)),
        }
    }

    /// Returns pages that could not be saved, unless a newer version is waiting.
    fn put_back(&mut self, pages: impl IntoIterator<Item = Unsaved>) {
        for (id, doc) in pages {
            if !self.0.iter().any(|(other, _)| *other == id) {
                self.0.push((id, doc));
            }
        }
    }

    /// Follows a page that got its definitive id.
    fn rename(&mut self, old: &str, new: &str) {
        for (id, _) in &mut self.0 {
            if id == old {
                *id = new.into();
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Autosave {
    queue: StoredValue<Queue>,
    /// Version each page has on the server, by id. A page without one is a draft:
    /// the server does not have it.
    versions: StoredValue<HashMap<String, String>>,
    /// Held while saving. Two saves on their way at the same time could reach
    /// the server out of order, and the older one would win.
    turn: StoredValue<Arc<Mutex<()>>>,
    #[cfg(feature = "hydrate")]
    timer: StoredValue<Option<leptos::leptos_dom::helpers::TimeoutHandle>>,
}

impl Autosave {
    pub(super) fn new() -> Self {
        Self {
            queue: StoredValue::new(Queue::default()),
            versions: StoredValue::default(),
            turn: StoredValue::new(Arc::new(Mutex::new(()))),
            #[cfg(feature = "hydrate")]
            timer: StoredValue::new(None),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.queue.with_value(|q| q.0.is_empty())
    }

    pub(super) fn set_version(&self, id: String, version: String) {
        self.versions.update_value(|v| {
            v.insert(id, version);
        });
    }

    fn version(&self, id: &str) -> Option<String> {
        self.versions.with_value(|v| v.get(id).cloned())
    }
}

impl EditorState {
    /// Queues the open page to be saved once changes pause.
    pub(super) fn save_later(&self) {
        let (id, doc) = (self.doc_id.get_untracked(), self.doc.get_untracked());
        self.autosave.queue.update_value(|q| q.put(id, doc));
        self.save_state.set(SaveState::Pending);

        #[cfg(feature = "hydrate")]
        {
            self.save_after(DELAY);
        }
    }

    /// Saves what is waiting without holding up the caller.
    pub fn save_now(&self) {
        #[cfg(feature = "hydrate")]
        {
            let state = *self;
            leptos::task::spawn_local(async move {
                state.flush().await;
            });
        }
    }

    /// Saves what is waiting and says whether nothing was left behind.
    ///
    /// Without an account "saving" means keeping the page in the browser. A page
    /// that fails to save stays in the queue, and the next flush tries it again;
    /// with an account it is also kept in the browser, so that it survives signing
    /// in again or closing the tab.
    pub async fn flush(self) -> bool {
        self.cancel_timer();
        let turn = self.autosave.turn.get_value();
        let _turn = turn.lock().await;

        let mut pages = self
            .autosave
            .queue
            .try_update_value(|q| std::mem::take(&mut q.0))
            .unwrap_or_default();
        if pages.is_empty() {
            return true;
        }

        if self.viewer.with_value(|v| *v == Viewer::Guest) {
            let kept = self.keep(&pages);
            if !kept {
                self.autosave.queue.update_value(|q| q.put_back(pages));
            }
            self.save_state.set(match kept {
                true => SaveState::Kept,
                false => SaveState::Failed {
                    error: ApiError::BrowserStorage,
                    kept,
                },
            });
            return kept;
        }

        self.save_state.set(SaveState::Saving);
        while let Some((id, doc)) = pages.first().cloned() {
            if let Err(error) = self.send(id, doc).await {
                let kept = self.keep(&pages);
                self.autosave.queue.update_value(|q| q.put_back(pages));
                // The server said when to come back, so nobody has to edit again
                // for the save to be retried.
                #[cfg(feature = "hydrate")]
                if let ApiError::RateLimited { retry_after_secs } = error {
                    self.save_after(std::time::Duration::from_secs(retry_after_secs.into()));
                }
                self.save_state.set(SaveState::Failed { error, kept });
                return false;
            }
            pages.remove(0);
        }

        // Anything queued meanwhile is newer than what was just saved: it has
        // already marked the state as pending and set its own timer.
        if self.autosave.is_empty() {
            self.save_state.set(SaveState::Saved);
        }
        true
    }

    /// Sends one page, and records where it landed.
    async fn send(self, id: String, doc: Document) -> Result<(), ApiError> {
        let account = self.account_id();
        let Saved {
            id: landed,
            updated_at,
        } = if self.autosave.version(&id).is_none() {
            save_new_document(id.clone(), doc, account).await?
        } else {
            match save_document(id.clone(), doc.clone(), account.clone()).await {
                // Deleted from another device while it was being edited here. The
                // edits become a new page instead of being lost.
                Err(ApiError::NotFound) if account.is_some() => {
                    recover_document(id.clone(), None, doc, account).await?
                }
                result => result?,
            }
        };
        self.autosave.set_version(landed.clone(), updated_at);
        if landed != id {
            self.autosave.queue.update_value(|q| q.rename(&id, &landed));
            if self.doc_id.with_untracked(|open| *open == id) {
                self.doc_id.set(landed);
            }
        }
        local::forget(&id);
        Ok(())
    }

    /// Keeps pages in the browser, and says whether it worked. With shared pages it
    /// never does: there is no account to give them back to.
    fn keep(&self, pages: &[Unsaved]) -> bool {
        let owner = match self.viewer.get_value() {
            Viewer::Everybody => return false,
            Viewer::Guest => None,
            Viewer::Account(account) => Some(account.id),
        };
        // Not `all`, which would stop at the first failure.
        pages
            .iter()
            .filter(|(id, doc)| {
                !local::keep(&Kept {
                    owner: owner.clone(),
                    id: id.clone(),
                    base: self.autosave.version(id),
                    doc: doc.clone(),
                    at: local::now(),
                })
            })
            .count()
            == 0
    }

    /// Keeps what is waiting in the browser, for a tab about to close. Returns
    /// whether that is enough to let it go.
    pub fn keep_before_leaving(&self) -> bool {
        let kept = self.autosave.queue.with_value(|q| self.keep(&q.0));
        kept && self.viewer.with_value(|v| *v == Viewer::Guest)
    }

    /// Drops what is waiting, once the account it belongs to is gone.
    pub fn forget_everything(&self) {
        self.cancel_timer();
        self.autosave.queue.set_value(Queue::default());
        self.save_state.set(SaveState::Saved);
    }

    /// Deletes the open page for good.
    pub async fn delete_open_page(self) -> Result<(), ApiError> {
        let id = self.doc_id.get_untracked();
        // An edit saved after the page is gone would bring it back.
        self.cancel_timer();
        let turn = self.autosave.turn.get_value();
        let _turn = turn.lock().await;
        match delete_document(id.clone(), self.account_id()).await {
            Ok(()) | Err(ApiError::NotFound) => {}
            Err(e) => return Err(e),
        }
        self.autosave
            .queue
            .update_value(|q| q.0.retain(|(other, _)| *other != id));
        local::forget(&id);
        Ok(())
    }

    #[cfg(feature = "hydrate")]
    fn save_after(&self, delay: std::time::Duration) {
        let state = *self;
        self.cancel_timer();
        let timer =
            leptos::leptos_dom::helpers::set_timeout_with_handle(move || state.save_now(), delay);
        self.autosave.timer.set_value(timer.ok());
    }

    fn cancel_timer(&self) {
        #[cfg(feature = "hydrate")]
        if let Some(timer) = self.autosave.timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::documents::{OpenDocument, Uploads};

    fn page(name: &str) -> Document {
        Document::blank(name)
    }

    fn open(name: &str, version: &str) -> OpenDocument {
        OpenDocument {
            id: name.into(),
            doc: page(name),
            updated_at: version.into(),
        }
    }

    fn waiting(queue: &Queue) -> Vec<(&str, &str)> {
        queue
            .0
            .iter()
            .map(|(id, doc)| (id.as_str(), doc.name.as_str()))
            .collect()
    }

    #[test]
    fn only_the_newest_version_of_a_page_waits() {
        let mut queue = Queue::default();
        queue.put("a".into(), page("a1"));
        queue.put("b".into(), page("b1"));
        queue.put("a".into(), page("a2"));
        assert_eq!(waiting(&queue), [("a", "a2"), ("b", "b1")]);
    }

    #[test]
    fn a_failed_save_does_not_replace_a_newer_edit() {
        let mut queue = Queue::default();
        queue.put("a".into(), page("a2"));
        queue.put_back([("a".into(), page("a1")), ("b".into(), page("b1"))]);
        assert_eq!(waiting(&queue), [("a", "a2"), ("b", "b1")]);
    }

    #[test]
    fn switching_pages_keeps_the_unsaved_edit_of_the_previous_one() {
        let owner = Owner::new();
        owner.set();
        let state = EditorState::new(open("a", "1"), Viewer::Everybody, Uploads::Off);
        assert!(state.autosave.is_empty());

        state.edit(|doc| doc.name = "edited".into());
        state.open(open("b", "1"));

        // The page just opened has nothing to save, and the state still says that
        // something is unsaved.
        state
            .autosave
            .queue
            .with_value(|q| assert_eq!(waiting(q), [("a", "edited")]));
        assert_eq!(state.save_state.get_untracked(), SaveState::Pending);
    }

    #[test]
    fn a_page_the_server_does_not_have_is_a_draft_until_it_is_edited() {
        let owner = Owner::new();
        owner.set();
        let state = EditorState::new(open("a", ""), Viewer::Guest, Uploads::Off);
        assert_eq!(state.save_state.get_untracked(), SaveState::Draft);
        assert!(state.save_state.get_untracked().is_safe_to_leave());
        assert!(state.autosave.is_empty() && state.autosave.version("a").is_none());

        state.open(open("b", "1"));
        assert_eq!(state.save_state.get_untracked(), SaveState::Saved);
        state.edit(|doc| doc.name = "edited".into());
        assert!(!state.save_state.get_untracked().is_safe_to_leave());
    }

    #[test]
    fn edits_waiting_follow_the_page_to_its_definitive_id() {
        let mut queue = Queue::default();
        queue.put("draft".into(), page("newer"));
        queue.rename("draft", "stored");
        assert_eq!(waiting(&queue), [("stored", "newer")]);
    }
}
