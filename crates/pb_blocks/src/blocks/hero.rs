use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{Align, HeroProps as HeroData, HeroVariant};

use crate::editable::Text;
use crate::hint::MissingImage;
use crate::ui::{ButtonLink, ButtonSize, ButtonVariant, Container, Section};
use crate::url::safe_image;

#[component]
pub fn Hero(block: BlockId, props: HeroData) -> impl IntoView {
    let HeroData {
        variant,
        eyebrow,
        title,
        subtitle,
        primary_cta,
        secondary_cta,
        image_url,
        align,
    } = props;

    let split = matches!(variant, HeroVariant::Split);
    let centered = !split && matches!(align, Align::Center);
    let show_eyebrow = matches!(variant, HeroVariant::WithEyebrow) && !eyebrow.is_empty();

    let text_align = if centered {
        "items-center text-center"
    } else {
        "items-start text-left"
    };

    let copy = view! {
        <div class=format!("flex flex-col gap-6 {text_align}")>
            {show_eyebrow
                .then(|| {
                    view! {
                        <span class="inline-flex items-center gap-2 rounded-full border border-primary/25 bg-primary/10 px-3 py-1 text-xs font-medium tracking-wide text-primary uppercase">
                            <Text block=block path="eyebrow" value=eyebrow />
                        </span>
                    }
                })}
            <h1 class="text-4xl font-semibold tracking-tight text-balance @3xl:text-5xl @5xl:text-6xl">
                <Text block=block path="title" value=title />
            </h1>
            {(!subtitle.is_empty())
                .then(|| {
                    view! {
                        <p class="max-w-2xl text-lg text-pretty text-muted-foreground">
                            <Text block=block path="subtitle" value=subtitle />
                        </p>
                    }
                })}
            <div class="flex flex-wrap gap-3">
                <ButtonLink href=primary_cta.href size=ButtonSize::Lg>
                    <Text block=block path="primary_cta.label" value=primary_cta.label />
                </ButtonLink>
                {secondary_cta
                    .map(|cta| {
                        view! {
                            <ButtonLink
                                href=cta.href
                                size=ButtonSize::Lg
                                variant=ButtonVariant::Outline
                            >
                                <Text block=block path="secondary_cta.label" value=cta.label />
                            </ButtonLink>
                        }
                    })}
            </div>
        </div>
    };

    view! {
        <Section class="bg-background py-20 @3xl:py-28">
            <Container>
                {if split {
                    view! {
                        <div class="grid items-center gap-12 @3xl:grid-cols-2">
                            {copy}
                            <HeroMedia image_url=image_url />
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div class="flex justify-center">{copy}</div> }.into_any()
                }}
            </Container>
        </Section>
    }
}

/// Media area of the split hero.
///
/// Without an image it draws a placeholder instead of collapsing: a split hero
/// with an empty half looks like a layout bug, not a pending field.
#[component]
fn HeroMedia(image_url: Option<String>) -> impl IntoView {
    match image_url.map(safe_image).filter(|u| !u.is_empty()) {
        Some(src) => view! {
            <img
                src=src
                alt=""
                class="aspect-[4/3] w-full rounded-xl border border-border object-cover shadow-sm"
            />
        }
            .into_any(),
        None => view! {
            <div class="grid aspect-[4/3] w-full place-items-center rounded-xl border border-dashed border-border bg-muted/40 text-sm text-muted-foreground">
                <MissingImage />
            </div>
        }
            .into_any(),
    }
}
