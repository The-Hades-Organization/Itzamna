use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::ChecklistProps as ChecklistData;

use crate::editable::Text;
use crate::icon::Icon;
use crate::ui::{Container, Section, SectionHeading, grid_cols};

#[component]
pub fn Checklist(block: BlockId, props: ChecklistData) -> impl IntoView {
    let ChecklistData {
        eyebrow,
        title,
        subtitle,
        icon,
        columns,
        items,
    } = props;

    view! {
        <Section class="bg-muted/40 py-20">
            <Container class="flex flex-col gap-10">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <ul class=format!("grid gap-x-8 gap-y-4 {}", grid_cols(columns.count()))>
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            view! {
                                <li class="flex items-start gap-3">
                                    <span class="mt-0.5 grid size-5 shrink-0 place-items-center rounded-full bg-primary/15 text-primary">
                                        <Icon name=icon class="size-3.5" />
                                    </span>
                                    <span class="text-sm text-pretty">
                                        <Text
                                            block=block
                                            path=format!("items.{i}")
                                            value=item
                                        />
                                    </span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Container>
        </Section>
    }
}
