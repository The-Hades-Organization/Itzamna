//! Round avatar that falls back to initials.
//!
//! Without a URL it shows the initials of the name. That is the normal state on the
//! canvas: people rarely paste the photos before writing the texts.

use leptos::prelude::*;
use tw_merge::tw_merge;

use crate::url::safe_image;

/// Initials of a name: the first letter of the first and of the last word.
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace().filter(|w| !w.is_empty());
    let first = words.next().and_then(|w| w.chars().next());
    let last = words.next_back().and_then(|w| w.chars().next());
    match (first, last) {
        (Some(a), Some(b)) => format!("{a}{b}").to_uppercase(),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".into(),
    }
}

#[component]
pub fn Avatar(
    #[prop(into)] name: String,
    // No `#[prop(optional)]` on purpose: with it Leptos would make the setter take a
    // `String` and wrap it, and every caller already has an `Option<String>` from the
    // model.
    url: Option<String>,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let class = tw_merge!("size-10 shrink-0 overflow-hidden rounded-full", class);

    match url.map(safe_image).filter(|u| !u.is_empty()) {
        Some(src) => view! {
            <img
                src=src
                alt=name
                loading="lazy"
                class=tw_merge!("object-cover", class)
            />
        }
        .into_any(),
        None => view! {
            <span class=tw_merge!(
                "grid place-items-center bg-muted text-xs font-medium text-muted-foreground",
                class,
            )>{initials(&name)}</span>
        }
        .into_any(),
    }
}
