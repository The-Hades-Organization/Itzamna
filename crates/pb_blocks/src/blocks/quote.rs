use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::QuoteProps as QuoteData;

use crate::editable::Text;
use crate::icon::QuoteMark;
use crate::ui::{Avatar, Container, Section};

/// Pull quote.
///
/// The component is not called `Quote` because the testimonials block already
/// uses that name for its inner card, and because `#[component] fn Quote` would
/// generate a `QuoteProps` that collides with the model's.
#[component]
pub fn PullQuote(block: BlockId, props: QuoteData) -> impl IntoView {
    let QuoteData {
        quote,
        author,
        role,
        avatar_url,
    } = props;

    view! {
        <Section class="bg-background py-20">
            <Container class="flex max-w-3xl flex-col items-center gap-8 text-center">
                <QuoteMark class="size-8 text-primary/30" />
                <blockquote class="text-2xl leading-snug font-medium text-balance @3xl:text-3xl">
                    <Text block=block path="quote" value=quote />
                </blockquote>
                <figcaption class="flex items-center gap-3">
                    <Avatar name=author.clone() url=avatar_url class="size-9" />
                    <div class="flex flex-col text-left">
                        <span class="text-sm font-medium">
                            <Text block=block path="author" value=author />
                        </span>
                        <span class="text-xs text-muted-foreground">
                            <Text block=block path="role" value=role />
                        </span>
                    </div>
                </figcaption>
            </Container>
        </Section>
    }
}
