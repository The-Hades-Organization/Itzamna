use leptos::prelude::*;
use leptos_meta::{Link, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::StaticSegment;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::hooks::use_query_map;
use pb_blocks::editable::{EditContext, TextEdit};

use crate::api::SignInProblem;
use crate::api::documents::{Session, open_latest};
use crate::editor::{AccountPanel, Canvas, Inspector, Notices, Palette, Toolbar};
use crate::i18n::{initial_locale, provide_i18n, use_i18n};
use crate::state::{EditorState, Failure, recover_kept, use_editor};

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
                        Ok(session) => view! { <EditorShell session=session /> }.into_any(),
                        Err(error) => {
                            view! {
                                <div class="grid h-dvh place-items-center p-8 text-center">
                                    <p class="text-sm text-destructive">
                                        {move || (i18n.t().open_failed)(&error.text(i18n.t()))}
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
fn EditorShell(session: Session) -> impl IntoView {
    let state = EditorState::new(session.page, session.viewer, session.uploads);
    // How the sign-in went comes in the address. Both the server and the browser
    // read it, so the hydrated page matches.
    let problem = use_query_map().with_untracked(|query| {
        let slug = query.get("sign_in")?;
        SignInProblem::from_slug(&slug)
    });
    state.failure.set(problem.map(Failure::SignIn));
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

    recover_kept(state);
    guard_unsaved(state);
    shortcuts(state);

    view! {
        <div class="flex h-dvh flex-col overflow-hidden bg-background text-foreground">
            <Toolbar />
            <AccountPanel />
            <Notices />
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

/// Asks before closing the tab while there are edits the server does not have.
fn guard_unsaved(state: EditorState) {
    #[cfg(feature = "hydrate")]
    Effect::new(move |_| {
        use leptos::wasm_bindgen::JsCast;

        window_event_listener(leptos::ev::beforeunload, move |ev| {
            // The text being typed only reaches the document when its field loses
            // focus, which closing the tab does not cause.
            let focused = document().active_element();
            if let Some(field) = focused.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = field.blur();
            }
            if state.save_state.with_untracked(|s| s.is_safe_to_leave()) {
                return;
            }
            if !state.keep_before_leaving() {
                state.save_now();
                ev.prevent_default();
            }
        });
    });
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
            let Some(document) = window().document() else {
                return;
            };

            let handler = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(
                move |ev: web_sys::KeyboardEvent| {
                    if ev.key() == "Escape" {
                        crate::editor::focus::leave_panel(state);
                    }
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
