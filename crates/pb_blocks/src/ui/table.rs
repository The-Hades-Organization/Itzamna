//! Table.
//!
//! The `overflow-x-auto` on the wrapper is not cosmetic: a four-column table does
//! not fit on a phone, and without it the whole page would scroll sideways instead
//! of just the table.

use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn Table(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class="w-full overflow-x-auto rounded-xl border border-border">
            <table class=tw_merge!("w-full caption-bottom text-sm", class)>{children()}</table>
        </div>
    }
}
