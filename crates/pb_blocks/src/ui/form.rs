//! Form fields.
//!
//! They are *visual*: they look right and send nothing. No block builds a
//! `<form action=...>` and the button is always `type="button"`. Wiring a real
//! destination is up to whoever publishes the page, and would take a backend that
//! the exported project does not have.
//!
//! Inside the editor the fields are `readonly`: typing on the canvas would suggest
//! that the text is saved, and it would not be.

use leptos::prelude::*;
use tw_merge::tw_merge;

const FIELD: &str = "w-full rounded-md border border-input bg-background px-3 py-2 text-sm \
                     shadow-xs outline-none transition-[color,box-shadow] \
                     placeholder:text-muted-foreground focus-visible:border-ring \
                     focus-visible:ring-[3px] focus-visible:ring-ring/50";

#[component]
pub fn TextField(
    #[prop(into)] input_type: String,
    #[prop(into)] placeholder: String,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <input
            type=input_type
            placeholder=placeholder
            readonly=cfg!(feature = "editable")
            class=tw_merge!(FIELD, "h-10", class)
        />
    }
}

#[component]
pub fn TextArea(
    #[prop(into)] placeholder: String,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    view! {
        <textarea
            placeholder=placeholder
            rows="4"
            readonly=cfg!(feature = "editable")
            class=tw_merge!(FIELD, "resize-y", class)
        ></textarea>
    }
}
