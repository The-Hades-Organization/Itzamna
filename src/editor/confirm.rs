//! Question before something that cannot be undone.

use leptos::html::Dialog;
use leptos::prelude::*;

use crate::i18n::use_i18n;

/// Shows while `open` is true, and sets it back to false when answered.
///
/// A native `<dialog>` opened as a modal: the browser keeps the focus inside,
/// closes on Escape, gives the focus back afterwards and puts it above everything,
/// even from inside a bar that scrolls.
#[component]
pub fn ConfirmDialog(
    open: RwSignal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] body: Signal<&'static str>,
    /// Text of the button that goes ahead.
    #[prop(into)]
    action: Signal<&'static str>,
    on_confirm: impl Fn() + Send + Sync + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    let dialog = NodeRef::<Dialog>::new();

    Effect::new(move |_| {
        let Some(dialog) = dialog.get() else {
            return;
        };
        match (open.get(), dialog.open()) {
            (true, false) => {
                let _ = dialog.show_modal();
            }
            (false, true) => dialog.close(),
            _ => {}
        }
    });

    view! {
        <dialog
            node_ref=dialog
            data-pb="confirm"
            aria-labelledby="confirm-title"
            aria-describedby="confirm-body"
            class="m-auto w-[calc(100%-2rem)] max-w-sm rounded-xl border border-border bg-popover text-popover-foreground shadow-lg backdrop:bg-foreground/40"
            on:close=move |_| open.set(false)
            // The content covers the whole dialog, so a click on the element itself
            // is a click outside.
            on:click=move |ev| {
                if ev.target() == ev.current_target() {
                    open.set(false);
                }
            }
            // The shortcuts of the editor must not change the page behind.
            on:keydown=move |ev| ev.stop_propagation()
        >
            <div class="flex flex-col gap-2 p-5">
                <h2 id="confirm-title" class="text-base font-semibold break-words">
                    {title}
                </h2>
                <p id="confirm-body" class="text-sm text-muted-foreground">
                    {body}
                </p>
                <div class="mt-3 flex justify-end gap-2">
                    <button
                        type="button"
                        autofocus
                        data-pb="confirm-no"
                        class="h-9 rounded-md border border-input bg-background px-4 text-sm font-medium transition-colors hover:bg-accent"
                        on:click=move |_| open.set(false)
                    >
                        {i18n.text(|m| m.cancel)}
                    </button>
                    <button
                        type="button"
                        data-pb="confirm-yes"
                        class="h-9 rounded-md bg-destructive px-4 text-sm font-medium text-destructive-foreground transition-colors hover:bg-destructive/90"
                        on:click=move |_| {
                            open.set(false);
                            on_confirm();
                        }
                    >
                        {action}
                    </button>
                </div>
            </div>
        </dialog>
    }
}
