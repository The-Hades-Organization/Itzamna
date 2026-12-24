//! Delayed autosave.
//!
//! The delay exists because an editing session produces many changes per second
//! (every step of a slider is one). Saving on each would flood the server; saving
//! only at the end would lose work.

use std::sync::Arc;

use futures_util::lock::Mutex;
use leptos::prelude::*;
use pb_model::Document;

use super::editor::{EditorState, SaveState};
use crate::api::documents::save_document;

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
}

#[derive(Clone, Copy)]
pub(super) struct Autosave {
    queue: StoredValue<Queue>,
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
            turn: StoredValue::new(Arc::new(Mutex::new(()))),
            #[cfg(feature = "hydrate")]
            timer: StoredValue::new(None),
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.queue.with_value(|q| q.0.is_empty())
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
            let state = *self;
            self.cancel_timer();
            let timer = leptos::leptos_dom::helpers::set_timeout_with_handle(
                move || state.save_now(),
                DELAY,
            );
            self.autosave.timer.set_value(timer.ok());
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
    /// A page that fails to save stays in the queue, and the next flush tries it
    /// again.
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

        self.save_state.set(SaveState::Saving);
        while let Some((id, doc)) = pages.first().cloned() {
            if let Err(e) = save_document(id, doc).await {
                self.autosave.queue.update_value(|q| q.put_back(pages));
                self.save_state.set(SaveState::Failed(e.to_string()));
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

    fn page(name: &str) -> Document {
        Document::blank(name)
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
        let state = EditorState::new("a".into(), page("a"));
        assert!(state.autosave.is_empty());

        state.edit(|doc| doc.name = "edited".into());
        state.open("b".into(), page("b"));

        // The page just opened has nothing to save, and the state still says that
        // something is unsaved.
        state
            .autosave
            .queue
            .with_value(|q| assert_eq!(waiting(q), [("a", "edited")]));
        assert_eq!(state.save_state.get_untracked(), SaveState::Pending);
    }
}
