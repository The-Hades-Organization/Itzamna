//! O canvas: a pagina sendo montada, mais o aparato de selecao e arraste.
//!
//! Todo o "chrome" (moldura de selecao, alca de arraste, botoes) vive aqui e
//! nunca em `pb_blocks` — e' o que garante que a pagina exportada saia limpa.

use leptos::prelude::*;
use pb_blocks::RenderBlock;
use pb_model::BlockInstance;

use crate::editor::dnd::{drop_on_canvas, end_drag, leave_canvas, over_canvas, start_drag};
use crate::state::{DragPayload, EditorState, use_editor};

#[component]
pub fn Canvas() -> impl IntoView {
    let state = use_editor();

    let frame_style = move || match state.viewport.get().width() {
        Some(w) => format!("max-width: {w}px"),
        None => String::new(),
    };

    view! {
        <div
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
                    on:dragover=move |ev| over_canvas(state, &ev)
                    on:drop=move |ev| drop_on_canvas(state, &ev)
                    on:dragleave=move |ev| leave_canvas(state, &ev)
                >
                    {move || render_blocks(state)}
                </div>
            </div>
        </div>
    }
}

/// Renderiza os blocos, com um slot de drop entre cada par.
///
/// Esta funcao le' apenas `doc` — nunca `drop_index`. Ler a posicao de drop aqui
/// reconstruiria a lista inteira a cada `dragover`, destacando do documento os
/// nos sobre os quais o arraste esta' acontecendo. Quem observa `drop_index` e'
/// cada [`DropSlot`], individualmente, e o que muda e' so' a classe dele.
///
/// A lista e' reconstruida quando o documento muda, em vez de usar `<For>`: a
/// chave de `<For>` seria o id do bloco, que nao muda quando as *props* mudam,
/// entao um bloco editado nao seria atualizado.
fn render_blocks(state: EditorState) -> Vec<AnyView> {
    let blocks = state.doc.with(|d| d.blocks.clone());
    let total = blocks.len();

    if total == 0 {
        return vec![
            view! { <DropSlot index=0 /> }.into_any(),
            empty_state(),
        ];
    }

    let mut out: Vec<AnyView> = Vec::with_capacity(total * 2 + 1);
    for (index, block) in blocks.into_iter().enumerate() {
        out.push(view! { <DropSlot index=index /> }.into_any());
        out.push(view! { <BlockFrame index=index block=block total=total /> }.into_any());
    }
    out.push(view! { <DropSlot index=total /> }.into_any());
    out
}

/// Onde um bloco cairia. Sempre presente no DOM, com altura zero quando inativo.
#[component]
fn DropSlot(index: usize) -> impl IntoView {
    let state = use_editor();
    view! {
        <div
            aria-hidden="true"
            data-pb-slot=index.to_string()
            class=move || {
                if state.drop_index.get() == Some(index) {
                    "h-1 bg-primary transition-[height]"
                } else {
                    "h-0 transition-[height]"
                }
            }
        ></div>
    }
}

fn empty_state() -> AnyView {
    view! {
        <div class="grid min-h-[60vh] place-items-center p-10 text-center">
            <div class="flex flex-col gap-2">
                <p class="text-lg font-medium">"Comece escolhendo um bloco"</p>
                <p class="text-sm text-muted-foreground">
                    "Abra a paleta e toque num bloco. No computador também dá para arrastar até aqui."
                </p>
            </div>
        </div>
    }
        .into_any()
}

/// Moldura de um bloco no canvas: selecao, alca de arraste e acoes.
#[component]
fn BlockFrame(index: usize, block: BlockInstance, total: usize) -> impl IntoView {
    let state = use_editor();
    let id = block.id;
    let kind = block.props.kind();

    let selected = move || state.is_selected(id);

    view! {
        <div
            data-pb-block=id.to_string()
            class=move || {
                let ring = if selected() {
                    "ring-2 ring-primary ring-offset-0"
                } else {
                    "ring-0 hover:ring-1 hover:ring-primary/40"
                };
                format!("group/frame relative isolate {ring}")
            }
            on:click=move |ev| {
                // O canvas limpa a selecao ao receber cliques; parar aqui evita
                // que selecionar um bloco imediatamente o desselecione.
                ev.stop_propagation();
                state.select(id);
            }
        >
            <div class=move || {
                let visible = if selected() {
                    "opacity-100"
                } else {
                    "opacity-0 group-hover/frame:opacity-100"
                };
                format!(
                    "absolute top-2 right-2 z-20 flex items-center gap-1 rounded-md border border-border bg-popover p-1 shadow-sm transition-opacity {visible}",
                )
            }>
                <span
                    class="hidden cursor-grab rounded px-2 py-1 text-xs font-medium text-muted-foreground select-none active:cursor-grabbing lg:inline"
                    draggable="true"
                    title="Arraste para reordenar"
                    on:dragstart=move |ev| start_drag(state, &ev, DragPayload::Move(id))
                    on:dragend=move |_| end_drag(state)
                >
                    {kind.label()}
                </span>
                <ChromeButton
                    label="Mover para cima"
                    disabled=Signal::derive(move || index == 0)
                    on_click=move || state.edit(|doc| doc.nudge(id, -1))
                >
                    "↑"
                </ChromeButton>
                <ChromeButton
                    label="Mover para baixo"
                    disabled=Signal::derive(move || index + 1 >= total)
                    on_click=move || state.edit(|doc| doc.nudge(id, 1))
                >
                    "↓"
                </ChromeButton>
                <ChromeButton
                    label="Duplicar"
                    disabled=Signal::derive(|| false)
                    on_click=move || {
                        state.edit(|doc| {
                            doc.duplicate(id);
                        })
                    }
                >
                    "⧉"
                </ChromeButton>
                <ChromeButton
                    label="Remover"
                    disabled=Signal::derive(|| false)
                    destructive=true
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

#[component]
fn ChromeButton(
    #[prop(into)] label: String,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(optional)] destructive: bool,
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
            title=label.clone()
            aria-label=label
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
