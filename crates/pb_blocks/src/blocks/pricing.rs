use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::PricingProps as PricingData;

use crate::editable::Text;
use crate::icon::Icon;
use crate::ui::{
    Badge, ButtonLink, ButtonVariant, Card, Container, Section, SectionHeading, grid_cols,
};
use pb_model::blocks::IconName;

#[component]
pub fn Pricing(block: BlockId, props: PricingData) -> impl IntoView {
    let PricingData {
        eyebrow,
        title,
        subtitle,
        plans,
        note,
    } = props;
    let columns = grid_cols(plans.len().clamp(1, 4));

    view! {
        <Section id="planos" class="bg-background py-20">
            <Container class="flex flex-col gap-12">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <div class=format!("grid items-start gap-6 {columns}")>
                    {plans
                        .into_iter()
                        .enumerate()
                        .map(|(i, plan)| {
                            // The highlighted plan is a bit larger and gets a frame in
                            // the brand color: it is the only visual sign of the
                            // recommended choice, and it goes away with `highlight`.
                            let card = if plan.highlight {
                                "gap-6 border-primary p-8 shadow-md ring-1 ring-primary/20"
                            } else {
                                "gap-6 p-8"
                            };
                            view! {
                                <Card class=card>
                                    <div class="flex flex-col gap-2">
                                        <div class="flex items-center justify-between gap-3">
                                            <h3 class="text-sm font-medium tracking-wide uppercase">
                                                <Text
                                                    block=block
                                                    path=format!("plans.{i}.name")
                                                    value=plan.name
                                                />
                                            </h3>
                                            {(!plan.badge.is_empty())
                                                .then(|| {
                                                    view! {
                                                        <Badge>
                                                            <Text
                                                                block=block
                                                                path=format!("plans.{i}.badge")
                                                                value=plan.badge
                                                            />
                                                        </Badge>
                                                    }
                                                })}
                                        </div>
                                        <p class="flex items-baseline gap-1">
                                            <span class="text-4xl font-semibold tracking-tight tabular-nums">
                                                <Text
                                                    block=block
                                                    path=format!("plans.{i}.price")
                                                    value=plan.price
                                                />
                                            </span>
                                            <span class="text-sm text-muted-foreground">
                                                <Text
                                                    block=block
                                                    path=format!("plans.{i}.period")
                                                    value=plan.period
                                                />
                                            </span>
                                        </p>
                                        <p class="text-sm text-pretty text-muted-foreground">
                                            <Text
                                                block=block
                                                path=format!("plans.{i}.description")
                                                value=plan.description
                                            />
                                        </p>
                                    </div>
                                    <ul class="flex flex-col gap-2.5 text-sm">
                                        {plan
                                            .features
                                            .into_iter()
                                            .enumerate()
                                            .map(|(f, feature)| {
                                                view! {
                                                    <li class="flex items-start gap-2.5">
                                                        <Icon
                                                            name=IconName::Check
                                                            class="mt-0.5 size-4 shrink-0 text-primary"
                                                        />
                                                        <span class="text-pretty">
                                                            <Text
                                                                block=block
                                                                path=format!("plans.{i}.features.{f}")
                                                                value=feature
                                                            />
                                                        </span>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                    <ButtonLink
                                        href=plan.cta.href
                                        variant=if plan.highlight {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Outline
                                        }
                                        class="mt-auto w-full"
                                    >
                                        <Text
                                            block=block
                                            path=format!("plans.{i}.cta.label")
                                            value=plan.cta.label
                                        />
                                    </ButtonLink>
                                </Card>
                            }
                        })
                        .collect_view()}
                </div>
                {(!note.is_empty())
                    .then(|| {
                        view! {
                            <p class="text-center text-xs text-muted-foreground">
                                <Text block=block path="note" value=note />
                            </p>
                        }
                    })}
            </Container>
        </Section>
    }
}
