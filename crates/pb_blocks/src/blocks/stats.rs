use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::StatsProps as StatsData;

use crate::editable::Text;
use crate::ui::{Container, Section, SectionHeading, grid_cols};

#[component]
pub fn Stats(block: BlockId, props: StatsData) -> impl IntoView {
    let StatsData {
        title,
        subtitle,
        columns,
        items,
    } = props;

    view! {
        <Section class="bg-background py-20">
            <Container class="flex flex-col gap-10">
                <SectionHeading
                    block=block
                    eyebrow=""
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <dl class=format!("grid gap-8 {}", grid_cols(columns.count()))>
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            view! {
                                <div class="flex flex-col items-center gap-1 text-center">
                                    <dt class="text-4xl font-semibold tracking-tight text-primary tabular-nums @3xl:text-5xl">
                                        <Text
                                            block=block
                                            path=format!("items.{i}.value")
                                            value=item.value
                                        />
                                    </dt>
                                    <dd class="max-w-[22ch] text-sm text-pretty text-muted-foreground">
                                        <Text
                                            block=block
                                            path=format!("items.{i}.label")
                                            value=item.label
                                        />
                                    </dd>
                                </div>
                            }
                        })
                        .collect_view()}
                </dl>
            </Container>
        </Section>
    }
}
