use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{FooterProps as FooterData, FooterVariant};

use crate::editable::Text;
use crate::ui::{Container, Section};
use crate::url::safe_link;

#[component]
pub fn Footer(block: BlockId, props: FooterData) -> impl IntoView {
    let FooterData {
        variant,
        brand,
        tagline,
        columns,
        copyright,
    } = props;
    let with_columns = matches!(variant, FooterVariant::Columns) && !columns.is_empty();

    view! {
        <Section class="border-t border-border bg-background py-14">
            <Container class="flex flex-col gap-10">
                {with_columns
                    .then(|| {
                        view! {
                            <div class="grid gap-10 @xl:grid-cols-2 @5xl:grid-cols-4">
                                <div class="flex flex-col gap-2 @5xl:col-span-2">
                                    <span class="font-semibold tracking-tight">
                                        <Text block=block path="brand" value=brand.clone() />
                                    </span>
                                    <p class="max-w-sm text-sm text-pretty text-muted-foreground">
                                        <Text block=block path="tagline" value=tagline.clone() />
                                    </p>
                                </div>
                                {columns
                                    .into_iter()
                                    .enumerate()
                                    .map(|(ci, col)| {
                                        view! {
                                            <div class="flex flex-col gap-3">
                                                <span class="text-sm font-medium">
                                                    <Text
                                                        block=block
                                                        path=format!("columns.{ci}.title")
                                                        value=col.title
                                                    />
                                                </span>
                                                <ul class="flex flex-col gap-2">
                                                    {col
                                                        .links
                                                        .into_iter()
                                                        .enumerate()
                                                        .map(|(li, link)| {
                                                            view! {
                                                                <li>
                                                                    <a
                                                                        href=safe_link(link.href)
                                                                        class="text-sm text-muted-foreground transition-colors hover:text-foreground"
                                                                    >
                                                                        <Text
                                                                            block=block
                                                                            path=format!(
                                                                                "columns.{ci}.links.{li}.label",
                                                                            )
                                                                            value=link.label
                                                                        />
                                                                    </a>
                                                                </li>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </ul>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                    })}
                <div class="flex flex-col gap-2 border-t border-border pt-6 text-sm text-muted-foreground @xl:flex-row @xl:items-center @xl:justify-between">
                    {(!with_columns)
                        .then(|| {
                            view! {
                                <span class="font-semibold tracking-tight text-foreground">
                                    <Text block=block path="brand" value=brand />
                                </span>
                            }
                        })}
                    <span>
                        <Text block=block path="copyright" value=copyright />
                    </span>
                </div>
            </Container>
        </Section>
    }
}
