use leptos::prelude::*;
use leptos_meta::{Link, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::StaticSegment;
use leptos_router::components::{Route, Router, Routes};
use pb_blocks::editable::{EditContext, TextEdit};

use crate::api::documents::{OpenDocument, open_latest};
use crate::editor::{Canvas, Inspector, Palette, Toolbar};
use crate::i18n::{initial_locale, provide_i18n, use_i18n};
use crate::state::{EditorState, use_editor};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang=initial_locale().tag()>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <AutoReload options=options.clone() />
                <HydrationScripts options />
                <MetaTags />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    let i18n = provide_i18n();

    view! {
        <Stylesheet id="leptos" href="/pkg/itzamna.css" />
        <Link rel="icon" type_="image/svg+xml" href="/favicon.svg" />
        <Title text="Itzamna" />
        <Router>
            <Routes fallback=move || view! { <p class="p-8">{i18n.text(|m| m.page_not_found)}</p> }>
                <Route path=StaticSegment("") view=EditorRoute />
            </Routes>
        </Router>
    }
}

/// Loads the document before mounting the editor.
///
/// Since it is a `Resource` read inside `Suspense`, SSR already delivers the right
/// page on the first paint — the editor never flashes a provisional document.
#[component]
fn EditorRoute() -> impl IntoView {
    let i18n = use_i18n();
    // Read untracked: the language decides how the first page is created, and
    // changing it later must not load the document again over unsaved edits.
    let opened = Resource::new(|| (), move |_| open_latest(i18n.locale_untracked()));

    view! {
        <Suspense fallback=move || {
            view! {
                <div class="grid h-dvh place-items-center text-sm text-muted-foreground">
                    {i18n.text(|m| m.loading)}
                </div>
            }
        }>
            {move || {
                opened
                    .get()
                    .map(|result| match result {
                        Ok(open) => view! { <EditorShell open=open /> }.into_any(),
                        Err(e) => {
                            let error = e.to_string();
                            view! {
                                <div class="grid h-dvh place-items-center p-8 text-center">
                                    <p class="text-sm text-destructive">
                                        {move || (i18n.t().open_failed)(&error)}
                                    </p>
                                </div>
                            }
                                .into_any()
                        }
                    })
            }}
        </Suspense>
    }
}

#[component]
fn EditorShell(open: OpenDocument) -> impl IntoView {
    let state = EditorState::new(open.id, open.doc);
    provide_context(state);

    // Wires up inline editing: the blocks emit the field's path and the new value;
    // resolving that path is the model's responsibility.
    provide_context(EditContext {
        on_commit: Callback::new(move |edit: TextEdit| {
            state.edit(move |doc| {
                if let Some(block) = doc.get_mut(edit.block) {
                    block.props.set_text(&edit.path, edit.value);
                }
            });
        }),
    });

    autosave(state);
    shortcuts(state);

    view! {
        <div class="flex h-dvh flex-col overflow-hidden bg-background text-foreground">
            <Toolbar />
            // On narrow screens the canvas takes the full width and the two panels
            // become overlaid drawers; from `lg` up it is a row of three columns
            // again. Note that the breakpoints here are *viewport* ones (`lg:`),
            // unlike the blocks, which respond to the width of the canvas through
            // container queries.
            <div class="relative flex min-h-0 flex-1">
                <Palette />
                <Canvas />
                <Inspector />
                <Backdrop />
            </div>
        </div>
    }
}

/// Darkens the canvas while a drawer is open, and closes it on tap.
///
/// Only exists below `lg`: with fixed columns there is nothing to close.
#[component]
fn Backdrop() -> impl IntoView {
    let state = use_editor();
    view! {
        <Show when=move || state.panel.get().is_some()>
            <div
                class="fixed inset-0 z-30 bg-foreground/40 lg:hidden"
                aria-hidden="true"
                on:click=move |_| state.close_panel()
            ></div>
        </Show>
    }
}

/// Delayed autosave.
///
/// The delay exists because an editing session produces many changes per second
/// (every step of a slider is one). Saving on each would flood the server; saving
/// only at the end would lose work.
fn autosave(state: EditorState) {
    #[cfg(feature = "hydrate")]
    {
        use crate::api::documents::save_document;
        use crate::state::SaveState;
        use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
        use leptos::task::spawn_local;
        use std::time::Duration;

        let pending: StoredValue<Option<TimeoutHandle>> = StoredValue::new(None);

        Effect::new(move |previous: Option<()>| {
            // Tracks the document.
            let doc = state.doc.get();

            // The first run only registers the dependency: the document just loaded
            // is already saved, and writing it back would only generate traffic and
            // touch `updated_at` for no reason.
            if previous.is_none() {
                return;
            }

            state.save_state.set(SaveState::Pending);
            if let Some(handle) = pending.get_value() {
                handle.clear();
            }

            let handle = set_timeout_with_handle(
                move || {
                    let id = state.doc_id.get_untracked();
                    state.save_state.set(SaveState::Saving);
                    spawn_local(async move {
                        match save_document(id, doc).await {
                            Ok(()) => state.save_state.set(SaveState::Saved),
                            Err(e) => state.save_state.set(SaveState::Failed(e.to_string())),
                        }
                    });
                },
                Duration::from_millis(1200),
            )
            .ok();
            pending.set_value(handle);
        });
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = state;
}

/// Global keyboard shortcuts of the editor.
fn shortcuts(state: EditorState) {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::JsCast;
        use leptos::wasm_bindgen::closure::Closure;

        Effect::new(move |_| {
            let Some(document) = window().document() else { return };

            let handler = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(
                move |ev: web_sys::KeyboardEvent| {
                    if !(ev.ctrl_key() || ev.meta_key()) {
                        return;
                    }
                    match ev.key().as_str() {
                        "z" | "Z" if ev.shift_key() => {
                            ev.prevent_default();
                            state.redo();
                        }
                        "z" | "Z" => {
                            ev.prevent_default();
                            state.undo();
                        }
                        "y" | "Y" => {
                            ev.prevent_default();
                            state.redo();
                        }
                        _ => {}
                    }
                },
            );
            let _ = document
                .add_event_listener_with_callback("keydown", handler.as_ref().unchecked_ref());
            handler.forget();
        });
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = state;
}
