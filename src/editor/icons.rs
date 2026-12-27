//! Icons of the toolbar and of the buttons in the panels.
//!
//! The paths come from [Lucide](https://lucide.dev) (ISC license). They live here
//! and not in `pb_blocks` because that crate travels with every exported project,
//! which has no use for them.

use leptos::prelude::*;

#[derive(Clone, Copy)]
pub enum Glyph {
    Plus,
    Trash,
    Undo,
    Redo,
    Download,
    Upload,
}

impl Glyph {
    fn shapes(self) -> &'static str {
        match self {
            Self::Plus => r#"<path d="M5 12h14" /><path d="M12 5v14" />"#,
            Self::Trash => {
                r#"<path d="M10 11v6" /><path d="M14 11v6" /><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" /><path d="M3 6h18" /><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />"#
            }
            Self::Undo => {
                r#"<path d="M9 14 4 9l5-5" /><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5 5.5 5.5 0 0 1-5.5 5.5H11" />"#
            }
            Self::Redo => {
                r#"<path d="m15 14 5-5-5-5" /><path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5 5.5 5.5 0 0 0 9.5 20H13" />"#
            }
            Self::Upload => {
                r#"<path d="M12 3v12" /><path d="m17 8-5-5-5 5" /><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />"#
            }
            Self::Download => {
                r#"<path d="M12 15V3" /><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" /><path d="m7 10 5 5 5-5" />"#
            }
        }
    }
}

/// Always next to a text, visible or for screen readers, so it is hidden from them.
#[component]
pub fn ToolbarIcon(glyph: Glyph) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
            class="size-3.5 shrink-0"
            inner_html=glyph.shapes()
        />
    }
}
