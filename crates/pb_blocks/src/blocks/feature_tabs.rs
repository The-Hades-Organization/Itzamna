use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{FeatureTabsProps as FeatureTabsData, IconName, MAX_TABS};

use crate::editable::Text;
use crate::hint::MissingImage;
use crate::icon::Icon;
use crate::ui::{Container, Section, SectionHeading};
use crate::url::safe_image;

/// The classes of one tab, spelled out.
///
/// Switching tabs is pure CSS: one hidden `<input type=radio>` per tab, and the
/// `peer-checked/tabN:` variants light up the label and show the panel. No
/// JavaScript, which keeps the exported page static.
///
/// The names have to be literals because Tailwind finds classes by scanning the
/// source: a `format!("peer/tab{i}")` would generate no CSS. Hence the
/// [`MAX_TABS`] ceiling: every possible tab has its line here.
fn tab_classes(i: usize) -> (&'static str, &'static str, &'static str) {
    match i {
        0 => (
            "peer/tab0 hidden",
            "peer-checked/tab0:border-primary peer-checked/tab0:bg-primary/10 peer-checked/tab0:text-primary",
            "order-2 hidden w-full peer-checked/tab0:block",
        ),
        1 => (
            "peer/tab1 hidden",
            "peer-checked/tab1:border-primary peer-checked/tab1:bg-primary/10 peer-checked/tab1:text-primary",
            "order-2 hidden w-full peer-checked/tab1:block",
        ),
        2 => (
            "peer/tab2 hidden",
            "peer-checked/tab2:border-primary peer-checked/tab2:bg-primary/10 peer-checked/tab2:text-primary",
            "order-2 hidden w-full peer-checked/tab2:block",
        ),
        3 => (
            "peer/tab3 hidden",
            "peer-checked/tab3:border-primary peer-checked/tab3:bg-primary/10 peer-checked/tab3:text-primary",
            "order-2 hidden w-full peer-checked/tab3:block",
        ),
        _ => (
            "peer/tab4 hidden",
            "peer-checked/tab4:border-primary peer-checked/tab4:bg-primary/10 peer-checked/tab4:text-primary",
            "order-2 hidden w-full peer-checked/tab4:block",
        ),
    }
}

#[component]
pub fn FeatureTabs(block: BlockId, props: FeatureTabsData) -> impl IntoView {
    let FeatureTabsData {
        eyebrow,
        title,
        subtitle,
        tabs,
    } = props;
    let name = format!("pb-tabs-{}", block.0);
    let tabs: Vec<_> = tabs.into_iter().take(MAX_TABS).collect();

    view! {
        <Section id="recursos" class="bg-background py-20">
            <Container class="flex flex-col gap-10">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                // Radios, labels and panels are all siblings: Tailwind's `peer` variant
                // compiles to `~`, the sibling combinator, which could not reach a label
                // nested in another box. `order-*` and the panel's `w-full` are what bring
                // back the tab row + content layout.
                <div class="flex flex-wrap items-center justify-center gap-2">
                    {tabs
                        .iter()
                        .enumerate()
                        .map(|(i, _)| {
                            let (input, _, _) = tab_classes(i);
                            view! {
                                <input
                                    type="radio"
                                    name=name.clone()
                                    id=format!("{name}-{i}")
                                    class=input
                                    checked=i == 0
                                />
                            }
                        })
                        .collect_view()}

                    {tabs
                        .iter()
                        .enumerate()
                        .map(|(i, tab)| {
                            let (_, active, _) = tab_classes(i);
                            // The label is plain text, edited in the properties
                            // panel: a click on it switches tabs and could not also
                            // place the cursor for typing.
                            view! {
                                <label
                                    for=format!("{name}-{i}")
                                    class=format!(
                                        "order-1 cursor-pointer rounded-lg border border-border px-4 py-2 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground {active}",
                                    )
                                >
                                    {tab.label.clone()}
                                </label>
                            }
                        })
                        .collect_view()}

                    {tabs
                        .into_iter()
                        .enumerate()
                        .map(|(i, tab)| {
                            let (_, _, panel) = tab_classes(i);
                            view! {
                                <div class=format!("{panel} pt-6")>
                                    <div class="grid items-center gap-10 @3xl:grid-cols-2">
                                        <div class="flex flex-col gap-4">
                                            <h3 class="text-2xl font-semibold tracking-tight text-balance">
                                                <Text
                                                    block=block
                                                    path=format!("tabs.{i}.title")
                                                    value=tab.title
                                                />
                                            </h3>
                                            <p class="text-base text-pretty text-muted-foreground">
                                                <Text
                                                    block=block
                                                    path=format!("tabs.{i}.description")
                                                    value=tab.description
                                                />
                                            </p>
                                            <ul class="flex flex-col gap-2 text-sm">
                                                {tab
                                                    .bullets
                                                    .into_iter()
                                                    .enumerate()
                                                    .map(|(b, bullet)| {
                                                        view! {
                                                            <li class="flex items-start gap-2.5">
                                                                <Icon
                                                                    name=IconName::Check
                                                                    class="mt-0.5 size-4 shrink-0 text-primary"
                                                                />
                                                                <span class="text-pretty">
                                                                    <Text
                                                                        block=block
                                                                        path=format!("tabs.{i}.bullets.{b}")
                                                                        value=bullet
                                                                    />
                                                                </span>
                                                            </li>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </ul>
                                        </div>
                                        <div class="aspect-video overflow-hidden rounded-xl border border-border bg-muted">
                                            {match tab.image_url.map(safe_image).filter(|u| !u.is_empty()) {
                                                Some(src) => {
                                                    view! {
                                                        <img
                                                            src=src
                                                            alt=""
                                                            loading="lazy"
                                                            class="size-full object-cover"
                                                        />
                                                    }
                                                        .into_any()
                                                }
                                                None => {
                                                    view! {
                                                        <span class="grid size-full place-items-center text-xs text-muted-foreground">
                                                            <MissingImage />
                                                        </span>
                                                    }
                                                        .into_any()
                                                }
                                            }}
                                        </div>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </Container>
        </Section>
    }
}
