//! The canvas: the page being assembled, plus the selection and drag apparatus.
//!
//! All the "chrome" (selection frame, drag handle, buttons) lives here and never
//! in `pb_blocks` — which is what guarantees that the exported page is clean.

use leptos::prelude::*;
use pb_blocks::RenderBlock;
use pb_blocks::hint::MissingImageHint;
use pb_model::BlockInstance;
use wasm_bindgen::JsCast;

use crate::editor::dnd::{drop_on_canvas, end_drag, leave_canvas, over_canvas, start_drag};
use crate::editor::focus::{focus_block_button, focus_inspector};
use crate::i18n::{I18n, use_i18n};
use crate::state::{DragPayload, Panel, Tab, use_editor};

#[component]
pub fn Canvas() -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    provide_context(MissingImageHint(i18n.text(|m| m.image_missing)));

    // The page may be written in a language other than the interface's: declaring
    // it here keeps pronunciation and hyphenation right inside the canvas.
    let page_lang = Memo::new(move |_| state.doc.with(|d| d.lang.tag()));

    // Dragging a theme slider or renaming the page changes the document many times
    // without touching the blocks; the memo keeps that from rebuilding them all.
    let blocks = Memo::new(move |_| state.doc.with(|d| d.blocks.clone()));

    let frame_style = move || match state.viewport.get().width() {
        Some(w) => format!("max-width: {w}px"),
        None => String::new(),
    };

    view! {
        <main
            class="min-w-0 flex-1 overflow-auto bg-muted/40 p-3 lg:p-6"
            on:click=move |_| state.selected.set(None)
        >
            <div
                class="mx-auto w-full rounded-xl shadow-sm ring-1 ring-border transition-[max-width] duration-200"
                style=frame_style
            >
                <style inner_html=move || {
                    state.doc.with(|d| d.theme.to_css(".pb-canvas"))
                }></style>

                <div
                    class=move || {
                        let dark = if state.doc.with(|d| d.theme.dark) { "dark" } else { "" };
                        format!(
                            "pb-canvas {dark} min-h-[60vh] overflow-hidden rounded-xl bg-background text-foreground",
                        )
                    }
                    style="font-family: var(--pb-font)"
                    lang=page_lang
                    on:dragover=move |ev| over_canvas(state, &ev)
                    on:drop=move |ev| drop_on_canvas(state, i18n.locale_untracked(), &ev)
                    on:dragleave=move |ev| leave_canvas(state, &ev)
                >
                    {move || render_blocks(blocks.get(), i18n)}
                </div>
            </div>
        </main>
    }
}

/// Renders the blocks, with a drop slot between each pair.
///
/// The view that calls this only tracks the blocks — never `drop_index`. Reading
/// the drop position here would rebuild the whole list on every `dragover`, detaching from the
/// document the nodes the drag is happening over. What observes `drop_index` is
/// each [`DropSlot`], individually, and all that changes is its class. The
/// language is not read here either, only by the labels that show it.
///
/// The list is rebuilt when a block changes, instead of using `<For>`: the
/// key of `<For>` would be the block's id, which does not change when the *props*
/// do, so an edited block would not be updated.
fn render_blocks(blocks: Vec<BlockInstance>, i18n: I18n) -> Vec<AnyView> {
    let total = blocks.len();

    if total == 0 {
        return vec![view! { <DropSlot index=0 /> }.into_any(), empty_state(i18n)];
    }

    let mut out: Vec<AnyView> = Vec::with_capacity(total * 2 + 1);
    for (index, block) in blocks.into_iter().enumerate() {
        out.push(view! { <DropSlot index=index /> }.into_any());
        out.push(view! { <BlockFrame index=index block=block total=total /> }.into_any());
    }
    out.push(view! { <DropSlot index=total /> }.into_any());
    out
}

/// Where a block would land. Always in the DOM, with zero height when inactive.
#[component]
fn DropSlot(index: usize) -> impl IntoView {
    let state = use_editor();
    view! {
        <div
            aria-hidden="true"
            data-pb-slot=index.to_string()
            class=move || {
                if state.drop_index.get() == Some(index) {
                    "h-1 bg-brand transition-[height]"
                } else {
                    "h-0 transition-[height]"
                }
            }
        ></div>
    }
}

fn empty_state(i18n: I18n) -> AnyView {
    view! {
        <div class="grid min-h-[60vh] place-items-center p-10 text-center">
            <div class="flex flex-col gap-2">
                <p class="text-lg font-medium">{i18n.text(|m| m.empty_page_title)}</p>
                <p class="text-sm text-muted-foreground">
                    {i18n.text(|m| m.empty_page_body)}
                </p>
            </div>
        </div>
    }
    .into_any()
}

/// Frame of a block on the canvas: selection, drag handle and actions.
#[component]
fn BlockFrame(index: usize, block: BlockInstance, total: usize) -> impl IntoView {
    let state = use_editor();
    let i18n = use_i18n();
    let id = block.id;
    let kind = block.props.kind();

    let selected = move || state.is_selected(id);

    view! {
        <div
            data-pb-block=id.to_string()
            data-pb-kind=kind.slug()
            role="group"
            aria-label=move || (i18n.t().block_name)(kind)
            class=move || {
                let ring = if selected() {
                    "ring-2 ring-brand ring-offset-0"
                } else {
                    "ring-0 hover:ring-1 hover:ring-brand/40"
                };
                format!("group/frame relative isolate {ring}")
            }
            on:click=move |ev| {
                // The canvas clears the selection when clicked; stopping here keeps
                // selecting a block from immediately deselecting it.
                ev.stop_propagation();
                stay_in_editor(&ev);
                state.select(id);
            }
        >
            <div class=move || {
                let visible = if selected() {
                    "opacity-100"
                } else {
                    "opacity-0 group-hover/frame:opacity-100 group-focus-within/frame:opacity-100"
                };
                format!(
                    "absolute top-2 right-2 z-20 flex items-center gap-1 rounded-md border border-border bg-popover p-1 shadow-sm transition-opacity {visible}",
                )
            }>
                <span
                    class="hidden cursor-grab rounded px-2 py-1 text-xs font-medium text-muted-foreground select-none active:cursor-grabbing lg:inline"
                    draggable="true"
                    title=i18n.text(|m| m.drag_to_reorder)
                    on:dragstart=move |ev| start_drag(state, &ev, DragPayload::Move(id))
                    on:dragend=move |_| end_drag(state)
                >
                    {move || (i18n.t().block_name)(kind)}
                </span>
                <ChromeButton
                    label=i18n.text(|m| m.edit_block)
                    disabled=Signal::derive(|| false)
                    action="edit"
                    on_click=move || {
                        state.select(id);
                        state.tab.set(Tab::Block);
                        state.panel.set(Some(Panel::Inspector));
                        focus_inspector();
                    }
                >
                    "✎"
                </ChromeButton>
                <ChromeButton
                    label=i18n.text(|m| m.move_up)
                    disabled=Signal::derive(move || index == 0)
                    action="up"
                    on_click=move || {
                        state.edit(|doc| doc.nudge(id, -1));
                        focus_block_button(id, "up");
                    }
                >
                    "↑"
                </ChromeButton>
                <ChromeButton
                    label=i18n.text(|m| m.move_down)
                    disabled=Signal::derive(move || index + 1 >= total)
                    action="down"
                    on_click=move || {
                        state.edit(|doc| doc.nudge(id, 1));
                        focus_block_button(id, "down");
                    }
                >
                    "↓"
                </ChromeButton>
                <ChromeButton
                    label=i18n.text(|m| m.duplicate)
                    disabled=Signal::derive(|| false)
                    action="duplicate"
                    on_click=move || {
                        state.edit(|doc| {
                            doc.duplicate(id);
                        });
                        focus_block_button(id, "duplicate");
                    }
                >
                    "⧉"
                </ChromeButton>
                <ChromeButton
                    label=i18n.text(|m| m.remove)
                    disabled=Signal::derive(|| false)
                    destructive=true
                    action="remove"
                    on_click=move || {
                        state
                            .edit(|doc| {
                                doc.remove(id);
                            });
                        if state.selected.get_untracked() == Some(id) {
                            state.selected.set(None);
                        }
                    }
                >
                    "✕"
                </ChromeButton>
            </div>

            <RenderBlock id=id props=block.props />
        </div>
    }
}

/// Keeps a click on a link of the page from leaving the editor.
///
/// Only links: preventing every click would also stop the FAQ items from opening
/// and the feature tabs from switching.
fn stay_in_editor(ev: &web_sys::MouseEvent) {
    let target = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok());
    if target.is_some_and(|el| matches!(el.closest("a"), Ok(Some(_)))) {
        ev.prevent_default();
    }
}

#[component]
fn ChromeButton(
    label: Signal<&'static str>,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(optional)] destructive: bool,
    /// Finds the button again after the canvas is rebuilt.
    action: &'static str,
    on_click: impl Fn() + 'static,
    children: Children,
) -> impl IntoView {
    let tone = if destructive {
        "hover:bg-destructive hover:text-destructive-foreground"
    } else {
        "hover:bg-accent hover:text-accent-foreground"
    };

    view! {
        <button
            type="button"
            title=label
            aria-label=label
            data-pb-act=action
            disabled=disabled
            class=format!(
                "grid size-9 place-items-center rounded text-sm transition-colors disabled:pointer-events-none disabled:opacity-30 lg:size-7 lg:text-xs {tone}",
            )
            on:click=move |ev| {
                ev.stop_propagation();
                on_click();
            }
        >
            {children()}
        </button>
    }
}
