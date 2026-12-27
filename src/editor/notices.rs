//! Strips below the toolbar: what went wrong, and where a draft lives.
//!
//! They wrap instead of scrolling like the toolbar does, because on a phone the end
//! of a message out of sight is a message nobody reads.

use leptos::prelude::*;

use crate::api::ApiError;
use crate::api::account::Viewer;
use crate::editor::account::SignInLink;
use crate::i18n::use_i18n;
use crate::state::{Failure, SaveState, use_editor};

#[component]
pub fn Notices() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let is_guest = state.viewer.with_value(|v| *v == Viewer::Guest);

    let failure = move || {
        let m = i18n.t();
        state.failure.get().map(|failure| match failure {
            Failure::OpenPage(e) => (m.page_open_failed)(&e.text(m)),
            Failure::DeletePage(e) => (m.delete_page_failed)(&e.text(m)),
            Failure::Export(e) => (m.export_failed)(&e.text(m)),
            Failure::Upload(e) => (m.upload_failed)(&e.text(m)),
            Failure::ImageNotPlaced => m.image_not_placed.into(),
            Failure::SignIn(problem) => problem.text(m).into(),
            Failure::Account(e) => (m.account_failed)(&e.text(m)),
            Failure::Recover(e) => (m.recover_failed)(&e.text(m)),
        })
    };
    let save_failure = move || {
        let m = i18n.t();
        state.save_state.with(|s| match s {
            SaveState::Failed { error, .. } => Some((m.save_failed)(&error.text(m))),
            _ => None,
        })
    };
    let session_ended = move || {
        state.save_state.with(|s| {
            matches!(
                s,
                SaveState::Failed {
                    error: ApiError::SignedOut,
                    ..
                }
            )
        })
    };

    view! {
        {move || {
            failure()
                .map(|text| {
                    view! {
                        <p role="alert" data-pb="page-error" class=format!("{STRIP} text-destructive")>
                            {text}
                        </p>
                    }
                })
        }}
        {move || {
            save_failure()
                .map(|text| {
                    view! {
                        <div role="alert" data-pb="save-error" class=format!("{STRIP} text-destructive")>
                            <p class="min-w-0">{text}</p>
                            {session_ended().then(|| view! { <SignInLink /> })}
                        </div>
                    }
                })
        }}
        {is_guest
            .then(|| {
                view! {
                    <div data-pb="guest-notice" class=format!("{STRIP} text-muted-foreground")>
                        <p class="min-w-0">{i18n.text(|m| m.guest_notice)}</p>
                        <SignInLink />
                    </div>
                }
            })}
    }
}

const STRIP: &str = "flex shrink-0 items-center justify-between gap-3 border-b border-border \
    bg-card px-3 py-1.5 text-xs lg:px-4";
