//! Brings back what the browser kept, once the editor is running.

use leptos::prelude::*;

use super::editor::{EditorState, Failure, SaveState};
use super::local;
use crate::api::ApiError;
use crate::api::account::Viewer;
use crate::api::documents::{OpenDocument, recover_document};

/// Without an account, opens the draft again. With one, stores the draft and the
/// edits that were left behind.
///
/// Runs after hydration, because the server does not know what the browser has.
pub fn recover_kept(state: EditorState) {
    Effect::new(move |_| {
        let viewer = state.viewer.get_value();
        let newer = ApiError::NewerFormat;
        let problem = match &viewer {
            Viewer::Guest if local::any_newer(None) => Some(Failure::OpenPage(newer)),
            Viewer::Account(a) if local::any_newer(Some(&a.id)) => Some(Failure::Recover(newer)),
            _ => None,
        };
        if problem.is_some() && state.failure.with_untracked(Option::is_none) {
            state.failure.set(problem);
        }
        match viewer {
            Viewer::Everybody => {}
            Viewer::Guest => open_draft(state),
            Viewer::Account(account) => {
                leptos::task::spawn_local(adopt(state, account.id));
            }
        }
    });
}

fn open_draft(state: EditorState) {
    let mut drafts = local::all().into_iter().map(|(_, kept)| kept);
    if let Some(draft) = drafts.rfind(|kept| kept.owner.is_none()) {
        state.open(OpenDocument {
            id: draft.id,
            doc: draft.doc,
            updated_at: String::new(),
        });
        state.save_state.set(SaveState::Kept);
    }
}

async fn adopt(state: EditorState, account: String) {
    let mut last = None;
    for (json, kept) in local::all() {
        if kept.owner.is_some_and(|owner| owner != account) {
            continue;
        }
        match recover_document(
            kept.id.clone(),
            kept.base,
            kept.doc.clone(),
            Some(account.clone()),
        )
        .await
        {
            Ok(saved) => {
                local::forget_unchanged(&kept.id, &json);
                last = Some(saved.id);
            }
            // It stays in the browser, and the next visit tries again.
            Err(e) => {
                state.failure.set(Some(Failure::Recover(e)));
                break;
            }
        }
    }
    let Some(id) = last else {
        return;
    };
    state.list_changes.update(|n| *n += 1);
    // Whoever is already editing another page is not interrupted.
    if !state.is_untouched() {
        return;
    }
    // The page may be newer than the draft, when this is a repeated call.
    if let Ok(page) = crate::api::documents::load_document(id).await
        && state.is_untouched()
    {
        state.open(page);
    }
}
