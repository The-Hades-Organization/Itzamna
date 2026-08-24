//! Card.
//!
//! Classes do componente `card` do [rust-ui](https://rust-ui.com) (MIT), sem o
//! conjunto de subcomponentes (`CardHeader`, `CardFooter`…): os blocos montam o
//! interior com o layout que cada um precisa, e uma hierarquia fixa so' atrapalharia.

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
