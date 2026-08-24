use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::VideoProps as VideoData;

use crate::editable::Text;
use crate::icon::Play;
use crate::ui::{Container, Section, SectionHeading};

#[component]
pub fn Video(block: BlockId, props: VideoData) -> impl IntoView {
    let VideoData { eyebrow, title, subtitle, embed_url, thumbnail_url, ratio, caption } = props;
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
                            // Sem URL de embed a capa entra no lugar: e' o que o
                            // canvas mostra enquanto o video nao existe, e evita
                            // um `<iframe src="">` que o navegador resolveria
                            // como a propria pagina.
                            view! {
                                <>
                                    {thumbnail_url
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
                                    src=embed_url
                                    title=""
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
