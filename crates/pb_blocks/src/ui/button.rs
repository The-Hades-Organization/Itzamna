//! Button.
//!
//! The Tailwind classes are those of [rust-ui](https://rust-ui.com)'s `button`
//! component (MIT). The mechanics were rewritten on top of `tw_merge!` instead of
//! the `variants!` macro because the macro's href-aware variant drags in a
//! `leptos_router` dependency, pointless in a landing page whose links are plain
//! anchors.

use leptos::prelude::*;
use tw_merge::tw_merge;

use crate::url::safe_link;

const BASE: &str = "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md \
                    text-sm font-medium transition-all disabled:pointer-events-none \
                    disabled:opacity-50 [&_svg]:pointer-events-none \
                    [&_svg:not([class*='size-'])]:size-4 shrink-0 [&_svg]:shrink-0 outline-none \
                    focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] \
                    w-fit cursor-pointer active:scale-[0.98] touch-manipulation select-none";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Link,
}

impl ButtonVariant {
    fn classes(self) -> &'static str {
        match self {
            Self::Primary => "bg-primary text-primary-foreground shadow-xs hover:bg-primary/90",
            Self::Secondary => {
                "bg-secondary text-secondary-foreground shadow-xs hover:bg-secondary/80"
            }
            Self::Outline => {
                "border bg-background shadow-xs hover:bg-accent hover:text-accent-foreground"
            }
            Self::Ghost => "hover:bg-accent hover:text-accent-foreground",
            Self::Link => "text-primary underline-offset-4 hover:underline",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl ButtonSize {
    fn classes(self) -> &'static str {
        match self {
            Self::Sm => "h-8 rounded-md gap-1.5 px-3",
            Self::Default => "h-9 px-4 py-2",
            Self::Lg => "h-11 rounded-md px-6 text-base",
        }
    }
}

pub fn button_class(variant: ButtonVariant, size: ButtonSize, extra: &str) -> String {
    tw_merge!(BASE, variant.classes(), size.classes(), extra)
}

/// A button that navigates. The common form in a landing page, where every CTA
/// points to an anchor or a URL.
#[component]
pub fn ButtonLink(
    #[prop(into)] href: String,
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <a href=safe_link(href) class=button_class(variant, size, &class)>
            {children()}
        </a>
    }
}

/// A button that sends the [`BlockForm`](super::BlockForm) it is in. In the editor it does nothing.
#[component]
pub fn Button(
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] size: ButtonSize,
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <button type=if cfg!(feature = "editable") { "button" } else { "submit" } class=button_class(variant, size, &class)>
            {children()}
        </button>
    }
}
