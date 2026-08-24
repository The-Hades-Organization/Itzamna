use leptos::prelude::*;
use leptos_meta::{Link, MetaTags, Stylesheet, Title, provide_meta_context};
use leptos_router::StaticSegment;
use leptos_router::components::{Route, Router, Routes};
use pb_blocks::editable::{EditContext, TextEdit};

use crate::api::documents::{OpenDocument, open_latest};
use crate::editor::{Canvas, Inspector, Palette, Toolbar};
use crate::state::{EditorState, use_editor};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="pt-BR">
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

    view! {
        <Stylesheet id="leptos" href="/pkg/page_builder.css" />
        <Link rel="icon" type_="image/svg+xml" href="/favicon.svg" />
        <Title text="Page Builder" />
        <Router>
            <Routes fallback=|| view! { <p class="p-8">"Página não encontrada"</p> }>
                <Route path=StaticSegment("") view=EditorRoute />
            </Routes>
        </Router>
    }
}

/// Carrega o documento antes de montar o editor.
///
/// Como e' um `Resource` lido dentro de `Suspense`, o SSR ja' entrega a pagina
/// certa na primeira pintura — o editor nunca pisca um documento provisorio.
#[component]
fn EditorRoute() -> impl IntoView {
    let opened = Resource::new(|| (), |_| open_latest());

    view! {
        <Suspense fallback=|| {
            view! {
                <div class="grid h-dvh place-items-center text-sm text-muted-foreground">
                    "Carregando…"
                </div>
            }
        }>
            {move || {
                opened
                    .get()
                    .map(|result| match result {
                        Ok(open) => view! { <EditorShell open=open /> }.into_any(),
                        Err(e) => {
                            view! {
                                <div class="grid h-dvh place-items-center p-8 text-center">
                                    <p class="text-sm text-destructive">
                                        {format!("Não foi possível abrir o editor: {e}")}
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

    // Liga a edicao inline: os blocos emitem o caminho do campo e o novo valor;
    // resolver esse caminho e' responsabilidade do modelo.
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
            // Em telas estreitas o canvas ocupa a largura toda e os dois
            // paineis viram gavetas sobrepostas; a partir de `lg` volta a ser
            // uma linha de tres colunas. Note que aqui os cortes sao de
            // *viewport* (`lg:`), ao contrario dos blocos, que respondem a'
            // largura do canvas por container query.
            <div class="relative flex min-h-0 flex-1">
                <Palette />
                <Canvas />
                <Inspector />
                <Backdrop />
            </div>
        </div>
    }
}

/// Escurece o canvas enquanto uma gaveta esta' aberta, e a fecha ao toque.
///
/// So' existe abaixo de `lg`: com as colunas fixas nao ha' nada a fechar.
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

/// Salvamento automatico com atraso.
///
/// O atraso existe porque uma sessao de edicao produz muitas mudancas por
/// segundo (cada tecla de slider e' uma). Salvar a cada uma inundaria o
/// servidor; salvar so' no fim perderia trabalho.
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
            // Acompanha o documento.
            let doc = state.doc.get();

            // A primeira execucao apenas registra a dependencia: o documento
            // recem-carregado ja' esta' salvo, e gravá-lo de volta so' geraria
            // trafego e mexeria no `updated_at` sem motivo.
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

/// Atalhos de teclado globais do editor.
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
