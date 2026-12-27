//! Block palette.
//!
//! Each item can be dragged; a click works too, adding the block to the end of
//! the page — there is no dragging on touch, and it cannot be the only way in.

use leptos::prelude::*;
use pb_model::blocks::{BlockGroup, BlockKind};

use crate::editor::dnd::{end_drag, start_drag};
use crate::editor::focus::leave_panel;
use crate::i18n::use_i18n;
use crate::state::{DragPayload, Panel, use_editor};

#[component]
pub fn Palette() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let open = move || state.panel.get() == Some(Panel::Palette);

    view! {
        <aside data-pb="palette" aria-label=i18n.text(|m| m.blocks) class=move || {
            format!(
                "fixed inset-y-0 left-0 z-40 flex w-72 max-w-[85vw] flex-col gap-6 overflow-y-auto \
                 border-r border-border bg-card p-4 transition-transform duration-200 lg:static \
                 lg:z-auto lg:w-64 lg:max-w-none lg:shrink-0 lg:translate-x-0 {}",
                if open() { "translate-x-0" } else { "invisible -translate-x-full lg:visible" },
            )
        }>
            <div class="flex items-center justify-between lg:hidden">
                <span class="text-sm font-semibold">{i18n.text(|m| m.blocks)}</span>
                <button
                    type="button"
                    class="grid size-9 place-items-center rounded-md text-muted-foreground transition-colors hover:bg-accent"
                    aria-label=i18n.text(|m| m.close)
                    on:click=move |_| leave_panel(state)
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
                                {move || (i18n.t().block_group)(group)}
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
    let i18n = use_i18n();

    view! {
        <button
            type="button"
            draggable="true"
            class="flex cursor-grab flex-col gap-0.5 rounded-lg border border-border bg-background p-3 text-left transition-colors hover:border-primary/40 hover:bg-accent active:cursor-grabbing"
            title=i18n.text(|m| m.add_block_hint)
            data-pb-palette=kind.slug()
            on:dragstart=move |ev| start_drag(state, &ev, DragPayload::New(kind))
            on:dragend=move |_| end_drag(state)
            on:click=move |_| {
                // The interface language, not the page's: it is the one the person
                // is reading while choosing the block.
                let locale = i18n.locale_untracked();
                let mut new_id = None;
                state.edit(|doc| new_id = Some(doc.push(kind.default_props_in(locale))));
                if let Some(id) = new_id {
                    state.select(id);
                }
                // On a phone the drawer covers the canvas: leaving it open would hide
                // the very block that was just added.
                state.close_panel();
            }
        >
            <span class="text-sm font-medium">{move || (i18n.t().block_name)(kind)}</span>
            <span class="text-xs text-muted-foreground">{move || (i18n.t().block_description)(kind)}</span>
        </button>
    }
}
