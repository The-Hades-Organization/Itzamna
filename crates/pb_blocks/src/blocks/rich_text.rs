use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{Align, RichTextProps as RichTextData};

use crate::editable::Text;
use crate::ui::{Container, Section};

#[component]
pub fn RichText(block: BlockId, props: RichTextData) -> impl IntoView {
    let RichTextData {
        title,
        paragraphs,
        align,
    } = props;
    let align_class = match align {
        Align::Center => "items-center text-center",
        Align::Left => "items-start text-left",
    };

    view! {
        <Section class="bg-background py-16">
            <Container class=format!("flex max-w-3xl flex-col gap-5 {align_class}")>
                {(!title.is_empty())
                    .then(|| {
                        view! {
                            <h2 class="text-2xl font-semibold tracking-tight text-balance @3xl:text-3xl">
                                <Text block=block path="title" value=title />
                            </h2>
                        }
                    })}
                {paragraphs
                    .into_iter()
                    .enumerate()
                    .map(|(i, para)| {
                        view! {
                            <p class="text-base leading-relaxed text-pretty text-muted-foreground">
                                <Text block=block path=format!("paragraphs.{i}") value=para />
                            </p>
                        }
                    })
                    .collect_view()}
            </Container>
        </Section>
    }
}
