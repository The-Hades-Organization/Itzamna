//! Card.
//!
//! Classes from [rust-ui](https://rust-ui.com)'s `card` component (MIT), without its
//! set of subcomponents (`CardHeader`, `CardFooter`...): each block lays out the
//! inside the way it needs, and a fixed hierarchy would only get in the way.

use leptos::prelude::*;
use tw_merge::tw_merge;

#[component]
pub fn Card(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=tw_merge!(
            "flex flex-col rounded-xl border border-border bg-card text-card-foreground shadow-sm",
            class,
        )>{children()}</div>
    }
}
