//! Layout primitives shared by the blocks.

use leptos::prelude::*;
use tw_merge::tw_merge;

/// Full-width band.
///
/// Carries `@container` instead of relying on viewport breakpoints. That is what
/// makes the editor's device switcher work without an iframe: the blocks respond to
/// the width of the canvas, not of the window. The exported page inherits the same
/// property, so it can be reused inside any column.
#[component]
pub fn Section(
    #[prop(into, optional)] id: String,
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <section id=id class=tw_merge!("@container w-full", class)>
            {children()}
        </section>
    }
}

/// Limits the reading width and applies the side padding.
#[component]
pub fn Container(
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div class=tw_merge!("mx-auto w-full max-w-6xl px-6", class)>{children()}</div>
    }
}

/// Grid classes for a number of columns.
///
/// The cuts are at `@xl` (576px) and `@5xl` (1024px) so that the tablet preview
/// (768px) lands on two columns and the desktop one on the full count.
pub fn grid_cols(columns: usize) -> &'static str {
    match columns {
        1 => "grid-cols-1",
        2 => "grid-cols-1 @xl:grid-cols-2",
        4 => "grid-cols-1 @xl:grid-cols-2 @5xl:grid-cols-4",
        _ => "grid-cols-1 @xl:grid-cols-2 @5xl:grid-cols-3",
    }
}
