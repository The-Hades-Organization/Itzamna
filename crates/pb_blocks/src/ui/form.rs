//! Form fields.
//!
//! In the exported page a [`BlockForm`] is an ordinary `<form>`, which works before the
//! wasm loads and without it. The server of the project receives it, in `src/forms.rs`.
//!
//! Inside the editor there is no form, and the fields are `readonly`: typing on the canvas
//! would suggest that the text is saved, and it would not be.

use leptos::prelude::*;
use pb_model::BlockId;
use tw_merge::tw_merge;

const FIELD: &str = "w-full rounded-md border border-input bg-background px-3 py-2 text-sm \
                     shadow-xs outline-none transition-[color,box-shadow] \
                     placeholder:text-muted-foreground focus-visible:border-ring \
                     focus-visible:ring-[3px] focus-visible:ring-ring/50";

/// The fields of a block and the button that sends them. They are named `f0`, `f1` and so
/// on, in the order of the block.
#[component]
pub fn BlockForm(block: BlockId, #[prop(into)] class: String, children: Children) -> impl IntoView {
    #[cfg(feature = "editable")]
    {
        let _ = block;
        view! { <div class=class>{children()}</div> }
    }
    #[cfg(not(feature = "editable"))]
    view! {
        <form method="post" action=format!("/forms/{}", block.0) class=class>
            {children()}
            // Nobody sees it, so whoever fills it in is a program.
            <input
                type="text"
                name="website"
                class="hidden"
                tabindex="-1"
                autocomplete="off"
                aria-hidden="true"
            />
        </form>
    }
}

#[component]
pub fn TextField(
    #[prop(into)] name: String,
    #[prop(into)] input_type: String,
    #[prop(into)] placeholder: String,
    #[prop(optional)] required: bool,
    /// For a field without a visible label.
    #[prop(into, optional)]
    label: Option<String>,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <input
            name=name
            required=required
            aria-label=label
            type=input_type
            placeholder=placeholder
            readonly=cfg!(feature = "editable")
            class=tw_merge!(FIELD, "h-10", class)
        />
    }
}

#[component]
pub fn TextArea(
    #[prop(into)] name: String,
    #[prop(into)] placeholder: String,
    #[prop(optional)] required: bool,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <textarea
            name=name
            required=required
            placeholder=placeholder
            rows="4"
            readonly=cfg!(feature = "editable")
            class=tw_merge!(FIELD, "resize-y", class)
        ></textarea>
    }
}
