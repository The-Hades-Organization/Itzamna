use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{StepsOrientation, StepsProps as StepsData};

use crate::editable::Text;
use crate::ui::{Container, Section, SectionHeading, grid_cols};

#[component]
pub fn Steps(block: BlockId, props: StepsData) -> impl IntoView {
    let StepsData {
        eyebrow,
        title,
        subtitle,
        orientation,
        items,
    } = props;
    let horizontal = matches!(orientation, StepsOrientation::Horizontal);

    let list_class = if horizontal {
        format!("grid gap-8 {}", grid_cols(items.len().clamp(1, 4)))
    } else {
        // The left border is the rail that connects the steps; the number sits on
        // top of it, through `-translate-x-1/2`.
        "flex flex-col gap-8 border-l border-border pl-8".to_string()
    };

    view! {
        <Section id="como-funciona" class="bg-muted/40 py-20">
            <Container class="flex flex-col gap-12">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=horizontal
                />
                <ol class=list_class>
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let number = view! {
                                <span class=format!(
                                    "grid size-9 shrink-0 place-items-center rounded-full bg-primary text-sm font-semibold text-primary-foreground {}",
                                    if horizontal { "" } else { "absolute -left-8 -translate-x-1/2" },
                                )>{i + 1}</span>
                            };
                            view! {
                                <li class=if horizontal {
                                    "flex flex-col gap-3"
                                } else {
                                    "relative flex flex-col gap-2"
                                }>
                                    {number}
                                    <h3 class="text-lg font-medium tracking-tight">
                                        <Text
                                            block=block
                                            path=format!("items.{i}.title")
                                            value=item.title
                                        />
                                    </h3>
                                    <p class="text-sm text-pretty text-muted-foreground">
                                        <Text
                                            block=block
                                            path=format!("items.{i}.description")
                                            value=item.description
                                        />
                                    </p>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
            </Container>
        </Section>
    }
}
