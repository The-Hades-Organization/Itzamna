//! Barra superior: pagina aberta, historico, previa, estado do salvamento.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::documents::{create_document, list_documents, load_document};
use crate::state::{Viewport, use_editor};

#[component]
pub fn Toolbar() -> impl IntoView {
    let state = use_editor();
    // Incrementado apos criar ou renomear, para a lista se atualizar.
    let refresh = RwSignal::new(0u32);
    let docs = Resource::new(move || refresh.get(), |_| list_documents());

    let open_doc = move |id: String| {
        if id == state.doc_id.get_untracked() {
            return;
        }
        spawn_local(async move {
            if let Ok(opened) = load_document(id).await {
                state.open(opened.id, opened.doc);
            }
        });
    };

    let new_doc = move || {
        spawn_local(async move {
            if let Ok(opened) = create_document("Nova página".into()).await {
                state.open(opened.id, opened.doc);
                refresh.update(|n| *n += 1);
            }
        });
    };

    view! {
        <header class="flex h-14 shrink-0 items-center justify-between gap-4 border-b border-border bg-card px-4">
            <div class="flex items-center gap-2">
                <span class="text-sm font-semibold tracking-tight">"Page Builder"</span>
                <input
                    class="h-8 w-52 rounded-md border border-input bg-background px-2.5 text-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
                    prop:value=move || state.doc.with(|d| d.name.clone())
                    aria-label="Nome da página"
                    on:change=move |ev| {
                        let name = event_target_value(&ev);
                        state.edit(move |doc| doc.name = name);
                        refresh.update(|n| *n += 1);
                    }
                />
                <Suspense fallback=|| ()>
                    {move || {
                        docs.get()
                            .and_then(Result::ok)
                            .map(|list| {
                                view! {
                                    <select
                                        class="h-8 max-w-44 rounded-md border border-input bg-background px-2 text-xs outline-none"
                                        aria-label="Trocar de página"
                                        on:change=move |ev| open_doc(event_target_value(&ev))
                                    >
                                        {list
                                            .into_iter()
                                            .map(|d| {
                                                let id = d.id.clone();
                                                let selected = move || state.doc_id.get() == id;
                                                view! {
                                                    <option value=d.id selected=selected>{d.name}</option>
                                                }
                                            })
                                            .collect_view()}
                                    </select>
                                }
                            })
                    }}
                </Suspense>
                <button
                    type="button"
                    class="h-8 rounded-md border border-input px-2.5 text-xs font-medium transition-colors hover:bg-accent"
                    title="Criar uma nova página"
                    on:click=move |_| new_doc()
                >
                    "Nova"
                </button>
            </div>

            <div class="flex items-center gap-1 rounded-lg border border-border p-0.5">
                {Viewport::ALL
                    .into_iter()
                    .map(|vp| {
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    format!(
                                        "rounded-md px-3 py-1 text-xs font-medium transition-colors {}",
                                        if state.viewport.get() == vp {
                                            "bg-primary text-primary-foreground"
                                        } else {
                                            "text-muted-foreground hover:bg-accent"
                                        },
                                    )
                                }
                                on:click=move |_| state.viewport.set(vp)
                            >
                                {vp.label()}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="flex items-center gap-2">
                <span class=move || {
                    let s = state.save_state.get();
                    format!(
                        "text-xs {}",
                        if s.is_error() { "text-destructive" } else { "text-muted-foreground" },
                    )
                }>{move || state.save_state.get().label()}</span>
                <ToolbarButton
                    label="Desfazer (Ctrl+Z)"
                    disabled=Signal::derive(move || !state.can_undo())
                    on_click=move || state.undo()
                >
                    "Desfazer"
                </ToolbarButton>
                <ToolbarButton
                    label="Refazer (Ctrl+Shift+Z)"
                    disabled=Signal::derive(move || !state.can_redo())
                    on_click=move || state.redo()
                >
                    "Refazer"
                </ToolbarButton>
                <ExportButton />
            </div>
        </header>
    }
}

/// Baixa o projeto Leptos gerado a partir do documento aberto.
///
/// E' um link comum para uma rota do Axum, e nao uma server function: o
/// navegador cuida do download do zip sem que os bytes passem pelo protocolo
/// de chamada de funcao.
#[component]
fn ExportButton() -> impl IntoView {
    let state = use_editor();
    let hosting = RwSignal::new(true);

    view! {
        <div class="flex items-center gap-2 border-l border-border pl-2">
            <label
                class="flex cursor-pointer items-center gap-1.5 text-xs text-muted-foreground"
                title="Inclui Dockerfile, docker-compose e fly.toml no zip"
            >
                <input
                    type="checkbox"
                    class="size-3.5 accent-[var(--color-primary)]"
                    prop:checked=move || hosting.get()
                    on:change=move |ev| hosting.set(event_target_checked(&ev))
                />
                "configs de deploy"
            </label>
            <a
                class="inline-flex h-8 items-center rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/90"
                href=move || {
                    format!(
                        "/export/{}.zip?hosting={}",
                        state.doc_id.get(),
                        if hosting.get() { "1" } else { "0" },
                    )
                }
                download=""
            >
                "Exportar"
            </a>
        </div>
    }
}

#[component]
fn ToolbarButton(
    #[prop(into)] label: String,
    #[prop(into)] disabled: Signal<bool>,
    on_click: impl Fn() + Send + Sync + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            title=label
            disabled=disabled
            class="h-8 rounded-md border border-input bg-background px-3 text-xs font-medium transition-colors hover:bg-accent disabled:pointer-events-none disabled:opacity-40"
            on:click=move |_| on_click()
        >
            {children()}
        </button>
    }
}
