use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{NewsletterProps as NewsletterData, NewsletterVariant};

use crate::editable::Text;
use crate::ui::{BlockForm, Button, ButtonVariant, Container, Section, TextField};

#[component]
pub fn Newsletter(block: BlockId, props: NewsletterData) -> impl IntoView {
    let NewsletterData {
        variant,
        title,
        subtitle,
        placeholder,
        button_label,
        note,
    } = props;
    let band = matches!(variant, NewsletterVariant::Band);

    // In the band variant the background is the brand color and the text inverts
    // with it; as a card the block sits framed on the normal page background.
    let (outer, inner, muted, button) = if band {
        (
            "bg-primary py-16 text-primary-foreground",
            "flex flex-col items-center gap-6 text-center",
            "text-primary-foreground/80",
            ButtonVariant::Secondary,
        )
    } else {
        (
            "bg-background py-16",
            "flex flex-col items-center gap-6 rounded-2xl border border-border bg-card p-10 text-center shadow-sm",
            "text-muted-foreground",
            ButtonVariant::Primary,
        )
    };

    view! {
        <Section id="newsletter" class=outer>
            <Container class=inner>
                <div class="flex flex-col items-center gap-3">
                    <h2 class="text-3xl font-semibold tracking-tight text-balance">
                        <Text block=block path="title" value=title />
                    </h2>
                    {(!subtitle.is_empty())
                        .then(|| {
                            view! {
                                <p class=format!("max-w-xl text-base text-pretty {muted}")>
                                    <Text block=block path="subtitle" value=subtitle />
                                </p>
                            }
                        })}
                </div>
                <BlockForm block=block class="flex w-full max-w-md flex-col gap-3 @xl:flex-row">
                    <TextField
                        name="f0"
                        required=true
                        label="Email"
                        input_type="email"
                        placeholder=placeholder
                        class="flex-1 bg-background text-foreground"
                    />
                    <Button variant=button class="h-10 w-full @xl:w-auto">
                        <Text block=block path="button_label" value=button_label />
                    </Button>
                </BlockForm>
                {(!note.is_empty())
                    .then(|| {
                        view! {
                            <p class=format!("text-xs {muted}")>
                                <Text block=block path="note" value=note />
                            </p>
                        }
                    })}
            </Container>
        </Section>
    }
}
