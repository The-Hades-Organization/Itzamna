//! The field of an image: its address, and a button that sends a file and fills it in.

use std::sync::Arc;

use leptos::prelude::*;
use pb_i18n::Messages;
use pb_model::BlockId;

use crate::api::ApiError;
use crate::api::documents::Uploads;
use crate::editor::fields::TextInput;
use crate::editor::icons::{Glyph, ToolbarIcon};
use crate::i18n::use_i18n;
use crate::state::{Failure, use_editor};

const BUTTON: &str = "inline-flex h-9 items-center justify-center gap-1.5 rounded-md border \
    border-input bg-background px-2.5 text-xs font-medium transition-colors hover:bg-accent lg:h-8";

#[derive(Clone, Copy, PartialEq)]
enum Note {
    NeedAccount,
    Uploading,
}

#[component]
pub fn ImageInput(
    block: BlockId,
    #[prop(into)] label: String,
    #[prop(into)] value: String,
    on_input: impl Fn(String) + Send + Sync + 'static,
) -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let on_input = Arc::new(on_input);
    let note = RwSignal::new(None::<Note>);
    let problem = RwSignal::new(None::<ApiError>);

    let send = {
        let on_input = on_input.clone();
        move |file: web_sys::File, field: usize| {
            if note.get_untracked() == Some(Note::Uploading) {
                return;
            }
            problem.set(None);
            if let Uploads::Allowed { max_kb } = state.uploads.get_value()
                && file.size() > f64::from(max_kb) * 1024.0
            {
                problem.set(Some(ApiError::ImageTooLarge { limit_kb: max_kb }));
                return;
            }
            note.set(Some(Note::Uploading));
            let on_input = on_input.clone();
            let id = state.uploading(block, field);
            leptos::task::spawn_local(async move {
                let sent = upload(file, state.account_id()).await;
                // Any edit rebuilds the panel, and this field may be gone by now.
                note.try_set(None);
                match sent {
                    Ok(url) => {
                        if !state.uploaded(id, Some(|| on_input(url))) {
                            state.failure.set(Some(Failure::ImageNotPlaced));
                        }
                    }
                    Err(error) => {
                        state.uploaded(id, None::<fn()>);
                        if let Some(Some(error)) = problem.try_set(Some(error)) {
                            state.failure.set(Some(Failure::Upload(error)));
                        }
                    }
                }
            });
        }
    };

    let button = match state.uploads.get_value() {
        Uploads::Off => None,
        Uploads::NeedAccount => Some(
            view! {
                <button
                    type="button"
                    data-pb="image-upload"
                    class=format!("{BUTTON} cursor-pointer")
                    on:click=move |_| note.set(Some(Note::NeedAccount))
                >
                    <ToolbarIcon glyph=Glyph::Upload />
                    {i18n.text(|m| m.upload_image)}
                </button>
            }
            .into_any(),
        ),
        Uploads::Allowed { .. } => {
            let uploading = move || note.get() == Some(Note::Uploading);
            Some(
                view! {
                    <label class=format!(
                        "{BUTTON} cursor-pointer focus-within:ring-[3px] focus-within:ring-ring/50",
                    )>
                        <ToolbarIcon glyph=Glyph::Upload />
                        <span>
                            {move || {
                                let m = i18n.t();
                                if uploading() { m.uploading } else { m.upload_image }
                            }}
                        </span>
                        <input
                            type="file"
                            data-pb="image-upload"
                            class="sr-only"
                            accept="image/png,image/jpeg,image/gif,image/webp"
                            disabled=uploading
                            on:change=move |ev| {
                                let input: web_sys::HtmlInputElement = event_target(&ev);
                                let file = input.files().and_then(|files| files.get(0));
                                // So that choosing the same file again is a change.
                                input.set_value("");
                                if let Some(file) = file {
                                    send(file, position(&input));
                                }
                            }
                        />
                    </label>
                }
                .into_any(),
            )
        }
    };

    view! {
        <div class="flex flex-col gap-1.5">
            <TextInput
                label=label
                value=value
                placeholder="https://…"
                on_input=move |url| on_input(url)
            />
            {button}
            {move || {
                (note.get() == Some(Note::NeedAccount))
                    .then(|| {
                        view! {
                            <p role="status" class="text-xs text-muted-foreground">
                                {i18n.text(|m| m.upload_needs_account)}
                            </p>
                        }
                    })
            }}
            {move || {
                problem
                    .get()
                    .map(|error| {
                        let m: &'static Messages = i18n.t();
                        view! {
                            <p role="alert" data-pb="image-error" class="text-xs text-destructive">
                                {(m.upload_failed)(&error.text(m))}
                            </p>
                        }
                    })
            }}
        </div>
    }
}

/// Which of the image fields of the panel `input` is.
fn position(input: &web_sys::Node) -> usize {
    let Ok(all) = document().query_selector_all("input[data-pb=image-upload]") else {
        return 0;
    };
    (0..all.length())
        .position(|i| all.get(i).is_some_and(|one| one.is_same_node(Some(input))))
        .unwrap_or(0)
}

/// Sends the file and returns its address.
#[cfg(feature = "hydrate")]
async fn upload(file: web_sys::File, account: Option<String>) -> Result<String, ApiError> {
    let url = match account {
        Some(id) => format!("/images?account={id}"),
        None => "/images".into(),
    };
    let response = super::request::post(&url, &file, None).await?;
    let body = super::request::text(&response).await?;
    serde_json::from_str(&body).map_err(|e| ApiError::Protocol(e.to_string()))
}

/// Only runs after somebody chose a file, which never happens on the server.
#[cfg(not(feature = "hydrate"))]
async fn upload(_file: web_sys::File, _account: Option<String>) -> Result<String, ApiError> {
    Err(ApiError::ImagesOff)
}
