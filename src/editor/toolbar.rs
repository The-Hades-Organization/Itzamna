//! Barra superior: pagina aberta, historico, previa, estado do salvamento.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api::documents::{create_document, list_documents, load_document};
use crate::state::{Panel, Viewport, use_editor};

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
        // Em telas estreitas a barra empilha em duas linhas e cada uma rola na
        // horizontal; a partir de `lg` volta a ser a linha unica de sempre.
        <header class="flex shrink-0 flex-col gap-2 border-b border-border bg-card px-3 py-2 lg:h-14 lg:flex-row lg:items-center lg:justify-between lg:gap-4 lg:px-4 lg:py-0">
            // Os dois botoes de gaveta ficam presos nas bordas e so' o miolo
            // rola: com tudo na mesma faixa rolavel, o "Ajustes" saia da tela e
            // o inspetor virava inalcancavel no celular.
            <div class="flex items-center gap-2 lg:contents">
                <PanelToggle panel=Panel::Palette label="Blocos">"☰"</PanelToggle>
                <div class="flex min-w-0 flex-1 items-center gap-2 overflow-x-auto lg:flex-none lg:overflow-visible">
                <span class="hidden text-sm font-semibold tracking-tight lg:inline">
                    "Page Builder"
                </span>
                <input
                    class="h-9 w-44 shrink-0 rounded-md border border-input bg-background px-2.5 text-sm outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 lg:h-8 lg:w-52"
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
                                        class="h-9 max-w-32 shrink-0 rounded-md border border-input bg-background px-2 text-xs outline-none lg:h-8 lg:max-w-44"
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
                    class="h-9 shrink-0 rounded-md border border-input px-2.5 text-xs font-medium transition-colors hover:bg-accent lg:h-8"
                    title="Criar uma nova página"
                    on:click=move |_| new_doc()
                >
                    "Nova"
                </button>
                </div>
                <PanelToggle panel=Panel::Inspector label="Ajustes">"⚙"</PanelToggle>
            </div>

            <div class="hidden items-center gap-1 rounded-lg border border-border p-0.5 lg:flex">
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

            <div class="flex items-center gap-2 overflow-x-auto lg:overflow-visible">
                <span class=move || {
                    let s = state.save_state.get();
                    format!(
                        "shrink-0 text-xs whitespace-nowrap {}",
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
        <div class="flex shrink-0 items-center gap-2 border-l border-border pl-2">
            <label
                class="hidden cursor-pointer items-center gap-1.5 text-xs whitespace-nowrap text-muted-foreground sm:flex"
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
                class="inline-flex h-9 shrink-0 items-center rounded-md bg-primary px-3 text-xs font-medium text-primary-foreground transition-colors hover:bg-primary/90 lg:h-8"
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
            class="h-9 shrink-0 rounded-md border border-input bg-background px-3 text-xs font-medium transition-colors hover:bg-accent disabled:pointer-events-none disabled:opacity-40 lg:h-8"
            on:click=move |_| on_click()
        >
            {children()}
        </button>
    }
}

/// Abre e fecha uma gaveta lateral. So' aparece abaixo de `lg`, onde a paleta e
/// o inspetor deixam de ser colunas fixas.
#[component]
fn PanelToggle(panel: Panel, #[prop(into)] label: String, children: Children) -> impl IntoView {
    let state = use_editor();
    let title = label.clone();

    view! {
        <button
            type="button"
            title=title
            aria-label=label
            class=move || {
                format!(
                    "grid size-9 shrink-0 place-items-center rounded-md border text-sm transition-colors lg:hidden {}",
                    if state.panel.get() == Some(panel) {
                        "border-primary bg-primary/10 text-primary"
                    } else {
                        "border-input hover:bg-accent"
                    },
                )
            }
            on:click=move |_| state.toggle_panel(panel)
        >
            {children()}
        </button>
    }
}
