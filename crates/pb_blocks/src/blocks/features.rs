use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::FeaturesProps as FeaturesData;

use crate::editable::Text;
use crate::icon::Icon;
use crate::ui::{Container, Section, SectionHeading, grid_cols};

#[component]
pub fn Features(block: BlockId, props: FeaturesData) -> impl IntoView {
    let FeaturesData {
        eyebrow,
        title,
        subtitle,
        columns,
        items,
    } = props;

    view! {
        <Section id="beneficios" class="bg-background py-20">
            <Container class="flex flex-col gap-12">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <div class=format!("grid gap-6 {}", grid_cols(columns.count()))>
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            view! {
                                <article class="flex flex-col gap-3 rounded-xl border border-border bg-card p-6 shadow-xs">
                                    <span class="grid size-10 place-items-center rounded-lg bg-primary/10 text-primary">
                                        <Icon name=item.icon />
                                    </span>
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
                                </article>
                            }
                        })
                        .collect_view()}
                </div>
            </Container>
        </Section>
    }
}
