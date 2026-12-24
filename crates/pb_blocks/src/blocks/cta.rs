use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{CtaProps as CtaData, CtaVariant};

use crate::editable::Text;
use crate::ui::{ButtonLink, ButtonSize, ButtonVariant, Container, Section};

#[component]
pub fn Cta(block: BlockId, props: CtaData) -> impl IntoView {
    let CtaData {
        variant,
        title,
        subtitle,
        primary_cta,
        secondary_cta,
    } = props;
    let band = matches!(variant, CtaVariant::Band);

    // In the band variant the background is the brand color, so the primary button
    // has to invert or it would vanish against it.
    let (wrapper, primary_variant) = if band {
        (
            "bg-primary text-primary-foreground",
            ButtonVariant::Secondary,
        )
    } else {
        (
            "border border-border bg-card text-card-foreground shadow-sm",
            ButtonVariant::Primary,
        )
    };

    view! {
        <Section id="cta" class="bg-background py-20">
            <Container>
                <div class=format!(
                    "flex flex-col items-center gap-6 rounded-2xl px-8 py-14 text-center {wrapper}",
                )>
                    <h2 class="text-3xl font-semibold tracking-tight text-balance @3xl:text-4xl">
                        <Text block=block path="title" value=title />
                    </h2>
                    {(!subtitle.is_empty())
                        .then(|| {
                            let tone = if band { "opacity-80" } else { "text-muted-foreground" };
                            view! {
                                <p class=format!("max-w-xl text-base text-pretty {tone}")>
                                    <Text block=block path="subtitle" value=subtitle />
                                </p>
                            }
                        })}
                    <div class="flex flex-wrap justify-center gap-3">
                        <ButtonLink
                            href=primary_cta.href
                            size=ButtonSize::Lg
                            variant=primary_variant
                        >
                            <Text block=block path="primary_cta.label" value=primary_cta.label />
                        </ButtonLink>
                        {secondary_cta
                            .map(|cta| {
                                view! {
                                    <ButtonLink
                                        href=cta.href
                                        size=ButtonSize::Lg
                                        variant=ButtonVariant::Ghost
                                    >
                                        <Text
                                            block=block
                                            path="secondary_cta.label"
                                            value=cta.label
                                        />
                                    </ButtonLink>
                                }
                            })}
                    </div>
                </div>
            </Container>
        </Section>
    }
}
