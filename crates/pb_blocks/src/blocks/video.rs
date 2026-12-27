use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::VideoProps as VideoData;

use crate::editable::Text;
use crate::icon::Play;
use crate::ui::{Container, Section, SectionHeading};
use crate::url::{safe_frame, safe_image};

#[component]
pub fn Video(block: BlockId, props: VideoData) -> impl IntoView {
    let VideoData {
        eyebrow,
        title,
        subtitle,
        embed_url,
        thumbnail_url,
        ratio,
        caption,
    } = props;
    let embed_url = safe_frame(embed_url);
    let frame_title = title.clone();
    let frame = format!(
        "relative overflow-hidden rounded-2xl border border-border bg-muted {}",
        ratio.class(),
    );

    view! {
        <Section id="video" class="bg-background py-20">
            <Container class="flex max-w-4xl flex-col gap-8">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <figure class="flex flex-col gap-3">
                    <div class=frame>
                        {if embed_url.is_empty() {
                            // Without an embed URL the cover takes its place: it is what
                            // the canvas shows until there is a video, and it avoids an
                            // `<iframe src="">`, which the browser would resolve to the
                            // page itself.
                            view! {
                                <>
                                    {thumbnail_url
                                        .map(safe_image)
                                        .filter(|u| !u.is_empty())
                                        .map(|src| {
                                            view! {
                                                <img
                                                    src=src
                                                    alt=""
                                                    loading="lazy"
                                                    class="size-full object-cover"
                                                />
                                            }
                                        })}
                                    <span class="absolute inset-0 grid place-items-center">
                                        <span class="grid size-16 place-items-center rounded-full bg-primary text-primary-foreground shadow-lg">
                                            <Play class="size-6 translate-x-0.5" />
                                        </span>
                                    </span>
                                </>
                            }
                                .into_any()
                        } else {
                            view! {
                                <iframe
                                    // What a player needs to run, to keep its settings, to
                                    // ask for a password and to open its site in another tab.
                                    sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-popups-to-escape-sandbox"
                                    src=embed_url
                                    title=frame_title
                                    allowfullscreen="true"
                                    class="size-full border-0"
                                ></iframe>
                            }
                                .into_any()
                        }}
                    </div>
                    {(!caption.is_empty())
                        .then(|| {
                            view! {
                                <figcaption class="text-center text-xs text-muted-foreground">
                                    <Text block=block path="caption" value=caption />
                                </figcaption>
                            }
                        })}
                </figure>
            </Container>
        </Section>
    }
}
