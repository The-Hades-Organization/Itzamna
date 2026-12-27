use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::GalleryProps as GalleryData;

use crate::editable::Text;
use crate::ui::{Container, Section, SectionHeading, grid_cols};
use crate::url::safe_image;

#[component]
pub fn Gallery(block: BlockId, props: GalleryData) -> impl IntoView {
    let GalleryData {
        eyebrow,
        title,
        subtitle,
        columns,
        ratio,
        items,
    } = props;
    let box_class = format!(
        "overflow-hidden rounded-xl border border-border bg-muted {}",
        ratio.class(),
    );

    view! {
        <Section id="galeria" class="bg-background py-20">
            <Container class="flex flex-col gap-10">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <div class=format!("grid gap-4 {}", grid_cols(columns.count()))>
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let src = safe_image(item.image_url);
                            view! {
                                <figure class="flex flex-col gap-2">
                                    <div class=box_class.clone()>
                                        {if src.is_empty() {
                                            view! {
                                                <span class="grid size-full place-items-center text-xs text-muted-foreground">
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
                                                    class="size-full object-cover"
                                                />
                                            }
                                                .into_any()
                                        }}
                                    </div>
                                    {(!item.caption.is_empty())
                                        .then(|| {
                                            view! {
                                                <figcaption class="text-xs text-muted-foreground">
                                                    <Text
                                                        block=block
                                                        path=format!("items.{i}.caption")
                                                        value=item.caption
                                                    />
                                                </figcaption>
                                            }
                                        })}
                                </figure>
                            }
                        })
                        .collect_view()}
                </div>
            </Container>
        </Section>
    }
}
