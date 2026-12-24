use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{Testimonial, TestimonialsProps as TestimonialsData, TestimonialsVariant};

use crate::editable::Text;
use crate::icon::StarFilled;
use crate::ui::{Avatar, Card, Container, Section, SectionHeading, grid_cols};

#[component]
pub fn Testimonials(block: BlockId, props: TestimonialsData) -> impl IntoView {
    let TestimonialsData {
        variant,
        eyebrow,
        title,
        subtitle,
        columns,
        items,
    } = props;
    let single = matches!(variant, TestimonialsVariant::Single);

    view! {
        <Section id="depoimentos" class="bg-muted/40 py-20">
            <Container class="flex flex-col gap-12">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                {if single {
                    // The highlight shows only the first item. The others stay in
                    // the document: switching the variant brings them back.
                    view! {
                        <div class="flex justify-center">
                            {items
                                .into_iter()
                                .take(1)
                                .map(|item| view! { <Highlight block=block index=0 item=item /> })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <div class=format!("grid items-start gap-6 {}", grid_cols(columns.count()))>
                            {items
                                .into_iter()
                                .enumerate()
                                .map(|(i, item)| view! { <Quote block=block index=i item=item /> })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }}
            </Container>
        </Section>
    }
}

/// The rating stars. Zero hides the whole row; anything above five saturates.
#[component]
fn Rating(rating: u8) -> impl IntoView {
    (rating > 0).then(|| {
        let filled = rating.min(5);
        view! {
            <div class="flex gap-0.5 text-primary" aria-label=format!("{filled}/5")>
                {(0..filled).map(|_| view! { <StarFilled /> }).collect_view()}
            </div>
        }
    })
}

#[component]
fn Author(
    block: BlockId,
    index: usize,
    #[prop(into)] name: String,
    #[prop(into)] role: String,
    avatar_url: Option<String>,
) -> impl IntoView {
    view! {
        <div class="flex items-center gap-3">
            <Avatar name=name.clone() url=avatar_url />
            <div class="flex flex-col">
                <span class="text-sm font-medium">
                    <Text block=block path=format!("items.{index}.name") value=name />
                </span>
                <span class="text-xs text-muted-foreground">
                    <Text block=block path=format!("items.{index}.role") value=role />
                </span>
            </div>
        </div>
    }
}

#[component]
fn Quote(block: BlockId, index: usize, item: Testimonial) -> impl IntoView {
    view! {
        <Card class="gap-5 p-6">
            <Rating rating=item.rating />
            <blockquote class="text-sm text-pretty">
                <Text block=block path=format!("items.{index}.quote") value=item.quote />
            </blockquote>
            <Author
                block=block
                index=index
                name=item.name
                role=item.role
                avatar_url=item.avatar_url
            />
        </Card>
    }
}

#[component]
fn Highlight(block: BlockId, index: usize, item: Testimonial) -> impl IntoView {
    view! {
        <figure class="flex max-w-3xl flex-col items-center gap-6 text-center">
            <Rating rating=item.rating />
            <blockquote class="text-2xl leading-snug font-medium text-balance @3xl:text-3xl">
                <Text block=block path=format!("items.{index}.quote") value=item.quote />
            </blockquote>
            <figcaption>
                <Author
                    block=block
                    index=index
                    name=item.name
                    role=item.role
                    avatar_url=item.avatar_url
                />
            </figcaption>
        </figure>
    }
}
