use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::LogoCloudProps as LogoCloudData;

use crate::editable::Text;
use crate::ui::{Container, Section};
use crate::url::safe_image;

#[component]
pub fn LogoCloud(block: BlockId, props: LogoCloudData) -> impl IntoView {
    let LogoCloudData {
        title,
        grayscale,
        items,
    } = props;
    let filter = if grayscale {
        "opacity-70 grayscale transition hover:opacity-100 hover:grayscale-0"
    } else {
        ""
    };

    view! {
        <Section class="bg-background py-14">
            <Container class="flex flex-col items-center gap-8">
                {(!title.is_empty())
                    .then(|| {
                        view! {
                            <p class="text-xs font-medium tracking-wide text-muted-foreground uppercase">
                                <Text block=block path="title" value=title />
                            </p>
                        }
                    })}
                <div class="flex flex-wrap items-center justify-center gap-x-12 gap-y-8">
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let src = safe_image(item.image_url);
                            // Without a URL the logo becomes a dashed box around its
                            // alternative text: the canvas shows the space the logo
                            // will take before any file exists.
                            if src.is_empty() {
                                view! {
                                    <span class="grid h-10 min-w-32 place-items-center rounded-md border border-dashed border-border px-4 text-xs text-muted-foreground">
                                        <Text
                                            block=block
                                            path=format!("items.{i}.alt")
                                            value=item.alt
                                        />
                                    </span>
                                }
                                    .into_any()
                            } else {
                                view! {
                                    <img
                                        src=src
                                        alt=item.alt
                                        loading="lazy"
                                        class=format!("h-8 w-auto object-contain {filter}")
                                    />
                                }
                                    .into_any()
                            }
                        })
                        .collect_view()}
                </div>
            </Container>
        </Section>
    }
}
