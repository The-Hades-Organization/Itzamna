//! Controls of the properties panel.
//!
//! They are deliberately small and non-generic: choices travel by index and the
//! caller maps them to the model's enum. A generic `Select<T>` would render the
//! same and cost far more friction with the Leptos props system.

use leptos::prelude::*;

use crate::editor::focus::{button_of_next_item, focus_later};
use crate::i18n::use_i18n;

/// Label + control.
#[component]
pub fn Field(#[prop(into)] label: String, children: Children) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">{label}</span>
            {children()}
        </label>
    }
}

const INPUT: &str = "h-9 w-full rounded-md border border-input bg-background px-2.5 text-sm \
                     outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 lg:h-8";

#[component]
pub fn TextInput(
    #[prop(into)] label: String,
    #[prop(into)] value: String,
    #[prop(into, optional)] placeholder: String,
    on_input: impl Fn(String) + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <Field label=label>
            <input
                class=INPUT
                prop:value=value
                placeholder=placeholder
                on:change=move |ev| on_input(event_target_value(&ev))
            />
        </Field>
    }
}

/// Choice between a few options, as segmented buttons.
#[component]
pub fn Choice(
    #[prop(into)] label: String,
    options: Vec<String>,
    selected: usize,
    on_select: impl Fn(usize) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let name = label.clone();
    view! {
        // Not a `Field`: a click on a `<label>` would press the first button.
        <div role="group" aria-label=name class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">{label}</span>
            <div class="flex flex-wrap gap-1 rounded-md border border-input p-0.5">
                {options
                    .into_iter()
                    .enumerate()
                    .map(|(i, opt)| {
                        let active = i == selected;
                        view! {
                            <button
                                type="button"
                                aria-pressed=active.to_string()
                                class=format!(
                                    "min-h-8 flex-1 rounded px-2 py-1.5 text-xs font-medium whitespace-nowrap transition-colors lg:min-h-0 lg:py-1 {}",
                                    if active {
                                        "bg-primary text-primary-foreground"
                                    } else {
                                        "text-muted-foreground hover:bg-accent"
                                    },
                                )
                                on:click=move |_| on_select(i)
                            >
                                {opt}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

#[component]
pub fn Toggle(
    #[prop(into)] label: String,
    value: bool,
    on_toggle: impl Fn(bool) + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <label class="flex cursor-pointer items-center justify-between gap-3 py-1">
            <span class="text-xs font-medium text-muted-foreground">{label}</span>
            <input
                type="checkbox"
                class="size-4 accent-[var(--color-primary)]"
                prop:checked=value
                on:change=move |ev| on_toggle(event_target_checked(&ev))
            />
        </label>
    }
}

#[component]
pub fn Slider(
    #[prop(into)] label: String,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    #[prop(into, optional)] suffix: String,
    on_input: impl Fn(f32) + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <Field label=format!("{label}  ·  {value:.2}{suffix}")>
            <input
                type="range"
                class="w-full accent-[var(--color-primary)]"
                min=min.to_string()
                max=max.to_string()
                step=step.to_string()
                prop:value=value.to_string()
                on:input=move |ev| {
                    if let Ok(v) = event_target_value(&ev).parse::<f32>() {
                        on_input(v);
                    }
                }
            />
        </Field>
    }
}

/// Heading of a group of fields.
#[component]
pub fn Group(#[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-3 border-t border-border pt-4 first:border-0 first:pt-0">
            <h3 class="text-xs font-semibold tracking-wide uppercase">{title}</h3>
            {children()}
        </section>
    }
}

/// Action bar of a list item: move up, move down, remove.
#[component]
pub fn ItemActions(
    /// Where the item is in its list.
    index: usize,
    #[prop(into)] title: String,
    on_up: impl Fn() + Send + Sync + 'static,
    on_down: impl Fn() + Send + Sync + 'static,
    on_remove: impl Fn() + Send + Sync + 'static,
) -> impl IntoView {
    let i18n = use_i18n();
    // What the arrows are for has to be heard too.
    let name = |action: Signal<&'static str>| {
        let title = title.clone();
        move || format!("{}: {title}", action.get())
    };
    let (up, down, remove) = (
        name(i18n.text(|m| m.move_up)),
        name(i18n.text(|m| m.move_down)),
        name(i18n.text(|m| m.remove)),
    );
    let btn = "grid size-8 place-items-center rounded text-sm text-muted-foreground \
               transition-colors hover:bg-accent hover:text-foreground lg:size-6 lg:text-xs";
    view! {
            <div data-pb-item=index.to_string() class="flex items-center justify-between gap-2">
                <span class="truncate text-xs font-medium">{title}</span>
                <div class="flex shrink-0 items-center gap-0.5">
                    <button type="button" class=btn title=i18n.text(|m| m.move_up) aria-label=up data-pb-act="up" on:click=move |ev| {
     let next = button_of_next_item(&ev, true); on_up(); focus_later(next);
    }>
                        "↑"
                    </button>
                    <button type="button" class=btn title=i18n.text(|m| m.move_down) aria-label=down data-pb-act="down" on:click=move |ev| {
     let next = button_of_next_item(&ev, false); on_down(); focus_later(next);
    }>
                        "↓"
                    </button>
                    <button
                        type="button"
                        class=format!("{btn} hover:bg-destructive hover:text-destructive-foreground")
                        title=i18n.text(|m| m.remove)
                        aria-label=remove
                        on:click=move |_| on_remove()
                    >
                        "✕"
                    </button>
                </div>
            </div>
        }
}

/// "Add item" button at the end of a list.
#[component]
pub fn AddButton(
    #[prop(into)] label: String,
    on_click: impl Fn() + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="h-9 rounded-md border border-dashed border-input text-xs font-medium text-muted-foreground transition-colors hover:border-primary/50 hover:text-foreground lg:h-8"
            on:click=move |_| on_click()
        >
            {label}
        </button>
    }
}

/// A list of texts: reorder, remove, add.
///
/// The text itself is edited on the canvas — only the *composition* of the list
/// changes here. It appears in almost every block, and writing it by hand
/// thirteen times was the panel's largest source of repetition.
#[component]
pub fn StringList(
    #[prop(into)] title: String,
    #[prop(into)] add_label: String,
    items: Vec<String>,
    /// `(index, -1 | 1)`
    on_move: impl Fn(usize, isize) + Copy + Send + Sync + 'static,
    on_remove: impl Fn(usize) + Copy + Send + Sync + 'static,
    on_add: impl Fn() + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <Group title=title>
            {items
                .into_iter()
                .enumerate()
                .map(|(i, item)| {
                    view! {
                        <ItemActions
                            index=i
                            title=item
                            on_up=move || on_move(i, -1)
                            on_down=move || on_move(i, 1)
                            on_remove=move || on_remove(i)
                        />
                    }
                })
                .collect_view()}
            <AddButton label=add_label on_click=on_add />
        </Group>
    }
}

/// One box per item of a list of objects, with the action bar on top.
#[component]
pub fn ItemBox(
    #[prop(into)] title: String,
    index: usize,
    on_move: impl Fn(usize, isize) + Copy + Send + Sync + 'static,
    on_remove: impl Fn(usize) + Copy + Send + Sync + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2 rounded-md border border-border p-2">
            <ItemActions
                index=index
                title=title
                on_up=move || on_move(index, -1)
                on_down=move || on_move(index, 1)
                on_remove=move || on_remove(index)
            />
            {children()}
        </div>
    }
}
