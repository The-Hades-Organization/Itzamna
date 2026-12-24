//! Short badge. Classes from [rust-ui](https://rust-ui.com)'s `badge` (MIT).

use leptos::prelude::*;
use tw_merge::tw_merge;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
}

impl BadgeVariant {
    fn classes(self) -> &'static str {
        match self {
            Self::Primary => "border-transparent bg-primary text-primary-foreground",
            Self::Secondary => "border-transparent bg-secondary text-secondary-foreground",
            Self::Outline => "border-border text-foreground",
        }
    }
}

#[component]
pub fn Badge(
    #[prop(optional)] variant: BadgeVariant,
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <span class=tw_merge!(
            "inline-flex w-fit shrink-0 items-center justify-center gap-1 rounded-md border \
             px-2 py-0.5 text-xs font-medium whitespace-nowrap",
            variant.classes(),
            class,
        )>{children()}</span>
    }
}
