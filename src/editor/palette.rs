//! Paleta de blocos.
//!
//! Cada item e' arrastavel; um clique tambem funciona, adicionando o bloco ao
//! fim da pagina — arrastar nao existe em touch, e a paleta nao pode ser a
//! unica porta de entrada.

use leptos::prelude::*;
use pb_model::blocks::{BlockGroup, BlockKind};

use crate::editor::dnd::{end_drag, start_drag};
use crate::state::{DragPayload, Panel, use_editor};

#[component]
pub fn Palette() -> impl IntoView {
    let state = use_editor();
    let open = move || state.panel.get() == Some(Panel::Palette);

    view! {
        <aside class=move || {
            format!(
                "fixed inset-y-0 left-0 z-40 flex w-72 max-w-[85vw] flex-col gap-6 overflow-y-auto \
                 border-r border-border bg-card p-4 transition-transform duration-200 lg:static \
                 lg:z-auto lg:w-64 lg:max-w-none lg:shrink-0 lg:translate-x-0 {}",
                if open() { "translate-x-0" } else { "-translate-x-full" },
            )
        }>
            <div class="flex items-center justify-between lg:hidden">
                <span class="text-sm font-semibold">"Blocos"</span>
                <button
                    type="button"
                    class="grid size-9 place-items-center rounded-md text-muted-foreground transition-colors hover:bg-accent"
                    aria-label="Fechar"
                    on:click=move |_| state.close_panel()
                >
                    "✕"
                </button>
            </div>
            {BlockGroup::ALL
                .into_iter()
                .map(|group| {
                    view! {
                        <section class="flex flex-col gap-2">
                            <h2 class="px-1 text-xs font-medium tracking-wide text-muted-foreground uppercase">
                                {group.label()}
                            </h2>
                            <div class="flex flex-col gap-1.5">
                                {BlockKind::ALL
                                    .into_iter()
                                    .filter(|k| k.group() == group)
                                    .map(|kind| view! { <PaletteItem kind=kind /> })
                                    .collect_view()}
                            </div>
                        </section>
                    }
                })
                .collect_view()}
        </aside>
    }
}

#[component]
fn PaletteItem(kind: BlockKind) -> impl IntoView {
    let state = use_editor();

    view! {
        <button
            type="button"
            draggable="true"
            class="flex cursor-grab flex-col gap-0.5 rounded-lg border border-border bg-background p-3 text-left transition-colors hover:border-primary/40 hover:bg-accent active:cursor-grabbing"
            title="Toque para adicionar ao fim da página, ou arraste para uma posição"
            on:dragstart=move |ev| start_drag(state, &ev, DragPayload::New(kind))
            on:dragend=move |_| end_drag(state)
            on:click=move |_| {
                let mut new_id = None;
                state.edit(|doc| new_id = Some(doc.push(kind.default_props())));
                if let Some(id) = new_id {
                    state.select(id);
                }
                // No celular a gaveta cobre o canvas: mante-la aberta esconderia
                // justamente o bloco que acabou de entrar.
                state.close_panel();
            }
        >
            <span class="text-sm font-medium">{kind.label()}</span>
            <span class="text-xs text-muted-foreground">{kind.description()}</span>
        </button>
    }
}
