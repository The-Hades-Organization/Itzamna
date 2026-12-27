use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::TeamProps as TeamData;

use crate::editable::Text;
use crate::icon::Social;
use crate::ui::{Avatar, Card, Container, Section, SectionHeading, grid_cols};
use crate::url::safe_link;

#[component]
pub fn Team(block: BlockId, props: TeamData) -> impl IntoView {
    let TeamData {
        eyebrow,
        title,
        subtitle,
        columns,
        members,
    } = props;

    view! {
        <Section id="equipe" class="bg-background py-20">
            <Container class="flex flex-col gap-12">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <div class=format!("grid items-start gap-6 {}", grid_cols(columns.count()))>
                    {members
                        .into_iter()
                        .enumerate()
                        .map(|(i, m)| {
                            view! {
                                <Card class="items-center gap-4 p-6 text-center">
                                    <Avatar name=m.name.clone() url=m.photo_url class="size-20" />
                                    <div class="flex flex-col gap-1">
                                        <h3 class="font-medium">
                                            <Text
                                                block=block
                                                path=format!("members.{i}.name")
                                                value=m.name
                                            />
                                        </h3>
                                        <p class="text-xs font-medium tracking-wide text-primary uppercase">
                                            <Text
                                                block=block
                                                path=format!("members.{i}.role")
                                                value=m.role
                                            />
                                        </p>
                                    </div>
                                    {(!m.bio.is_empty())
                                        .then(|| {
                                            view! {
                                                <p class="text-sm text-pretty text-muted-foreground">
                                                    <Text
                                                        block=block
                                                        path=format!("members.{i}.bio")
                                                        value=m.bio
                                                    />
                                                </p>
                                            }
                                        })}
                                    {(!m.socials.is_empty())
                                        .then(|| {
                                            view! {
                                                <div class="flex gap-3 text-muted-foreground">
                                                    {m
                                                        .socials
                                                        .into_iter()
                                                        .map(|s| {
                                                            view! {
                                                                <a
                                                                    href=safe_link(s.href)
                                                                    aria-label=s.network.label()
                                                                    class="transition-colors hover:text-foreground"
                                                                >
                                                                    <Social network=s.network />
                                                                </a>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </div>
                                            }
                                        })}
                                </Card>
                            }
                        })
                        .collect_view()}
                </div>
            </Container>
        </Section>
    }
}
