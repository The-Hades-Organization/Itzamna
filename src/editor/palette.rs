//! Paleta de blocos.
//!
//! Cada item e' arrastavel; um clique tambem funciona, adicionando o bloco ao
//! fim da pagina — arrastar nao existe em touch, e a paleta nao pode ser a
//! unica porta de entrada.

use leptos::prelude::*;
use pb_model::blocks::{BlockGroup, BlockKind};

use crate::editor::dnd::{end_drag, start_drag};
use crate::state::{DragPayload, use_editor};

#[component]
pub fn Palette() -> impl IntoView {
    view! {
        <aside class="flex w-64 shrink-0 flex-col gap-6 overflow-y-auto border-r border-border bg-card p-4">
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
            title="Arraste para o canvas ou clique para adicionar ao fim"
            on:dragstart=move |ev| start_drag(state, &ev, DragPayload::New(kind))
            on:dragend=move |_| end_drag(state)
            on:click=move |_| {
                let mut new_id = None;
                state.edit(|doc| new_id = Some(doc.push(kind.default_props())));
                if let Some(id) = new_id {
                    state.select(id);
                }
            }
        >
            <span class="text-sm font-medium">{kind.label()}</span>
            <span class="text-xs text-muted-foreground">{kind.description()}</span>
        </button>
    }
}
