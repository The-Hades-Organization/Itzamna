//! Hints addressed to whoever is editing the page, not to its visitors.

use leptos::prelude::*;

/// What an empty image box says inside the editor, in the interface's language.
///
/// Provided by the editor through context. It is absent on the exported page,
/// which shows the empty box alone: "set the image in the side panel" would mean
/// nothing to a visitor.
#[derive(Clone, Copy)]
pub struct MissingImageHint(pub Signal<&'static str>);

#[component]
pub fn MissingImage() -> impl IntoView {
    use_context::<MissingImageHint>().map(|hint| view! { <span>{hint.0}</span> })
}
