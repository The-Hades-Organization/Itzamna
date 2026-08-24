//! Avatar circular com recuo para iniciais.
//!
//! Sem URL, mostra as iniciais do nome. E' o estado normal no canvas — quem
//! monta a pagina raramente cola as fotos antes de escrever os textos.

use leptos::prelude::*;
use tw_merge::tw_merge;

/// Iniciais de um nome: a primeira letra da primeira e da ultima palavra.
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
    // Sem `#[prop(optional)]` de proposito: com ele o Leptos faria o setter
    // aceitar `String` e embrulhar sozinho, e todo chamador ja' tem um
    // `Option<String>` vindo do modelo.
    url: Option<String>,
    #[prop(into, optional)] class: String,
) -> impl IntoView {
    let class = tw_merge!("size-10 shrink-0 overflow-hidden rounded-full", class);

    match url.filter(|u| !u.is_empty()) {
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
