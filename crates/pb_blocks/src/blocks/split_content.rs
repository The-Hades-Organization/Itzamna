use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{IconName, ImageSide, SplitContentProps as SplitContentData};

use crate::editable::Text;
use crate::hint::MissingImage;
use crate::icon::Icon;
use crate::ui::{ButtonLink, Container, Section};
use crate::url::safe_image;

#[component]
pub fn SplitContent(block: BlockId, props: SplitContentData) -> impl IntoView {
    let SplitContentData {
        eyebrow,
        title,
        paragraphs,
        bullets,
        image_url,
        image_alt,
        image_side,
        ratio,
        cta,
    } = props;

    // The image comes last in the HTML, which is the reading order and what a
    // screen reader follows. When it should appear on the left it is CSS that swaps
    // them, and only from two columns up: stacked, text always comes first.
    let image_order = match image_side {
        ImageSide::Left => "@3xl:order-first",
        ImageSide::Right => "",
    };

    view! {
        <Section class="bg-background py-20">
            <Container class="grid items-center gap-12 @3xl:grid-cols-2">
                <div class="flex flex-col items-start gap-5">
                    {(!eyebrow.is_empty())
                        .then(|| {
                            view! {
                                <span class="inline-flex items-center rounded-full border border-primary/25 bg-primary/10 px-3 py-1 text-xs font-medium tracking-wide text-primary uppercase">
                                    <Text block=block path="eyebrow" value=eyebrow />
                                </span>
                            }
                        })}
                    <h2 class="text-3xl font-semibold tracking-tight text-balance @3xl:text-4xl">
                        <Text block=block path="title" value=title />
                    </h2>
                    {paragraphs
                        .into_iter()
                        .enumerate()
                        .map(|(i, para)| {
                            view! {
                                <p class="text-base text-pretty text-muted-foreground">
                                    <Text
                                        block=block
                                        path=format!("paragraphs.{i}")
                                        value=para
                                    />
                                </p>
                            }
                        })
                        .collect_view()}
                    {(!bullets.is_empty())
                        .then(|| {
                            view! {
                                <ul class="flex flex-col gap-2.5 text-sm">
                                    {bullets
                                        .into_iter()
                                        .enumerate()
                                        .map(|(i, bullet)| {
                                            view! {
                                                <li class="flex items-start gap-2.5">
                                                    <Icon
                                                        name=IconName::Check
                                                        class="mt-0.5 size-4 shrink-0 text-primary"
                                                    />
                                                    <span class="text-pretty">
                                                        <Text
                                                            block=block
                                                            path=format!("bullets.{i}")
                                                            value=bullet
                                                        />
                                                    </span>
                                                </li>
                                            }
                                        })
                                        .collect_view()}
                                </ul>
                            }
                        })}
                    {cta
                        .map(|cta| {
                            view! {
                                <ButtonLink href=cta.href class="mt-2">
                                    <Text block=block path="cta.label" value=cta.label />
                                </ButtonLink>
                            }
                        })}
                </div>
                <div class=format!(
                    "overflow-hidden rounded-2xl border border-border bg-muted {} {image_order}",
                    ratio.class(),
                )>
                    {match image_url.map(safe_image).filter(|u| !u.is_empty()) {
                        Some(src) => {
                            view! {
                                <img
                                    src=src
                                    alt=image_alt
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
            </Container>
        </Section>
    }
}
