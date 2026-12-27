use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{ContactFormProps as ContactFormData, FieldKind};

use crate::editable::Text;
use crate::ui::{BlockForm, Button, Container, Section, SectionHeading, TextArea, TextField};

#[component]
pub fn ContactForm(block: BlockId, props: ContactFormData) -> impl IntoView {
    let ContactFormData {
        eyebrow,
        title,
        subtitle,
        fields,
        button_label,
        note,
    } = props;

    view! {
        <Section id="contato" class="bg-muted/40 py-20">
            <Container class="flex max-w-2xl flex-col gap-10">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <BlockForm
                    block=block
                    class="flex flex-col gap-4 rounded-2xl border border-border bg-card p-8 shadow-sm"
                >
                    {fields
                        .into_iter()
                        .enumerate()
                        .map(|(i, field)| {
                            let long = matches!(field.kind, FieldKind::LongText);
                            let input_type = field.kind.input_type();
                            view! {
                                <label class="flex flex-col gap-1.5">
                                    <span class="text-sm font-medium">
                                        <Text
                                            block=block
                                            path=format!("fields.{i}.label")
                                            value=field.label
                                        />
                                        {field.required.then(|| view! { <span class="text-destructive">" *"</span> })}
                                    </span>
                                    {if long {
                                        view! { <TextArea name=format!("f{i}") required=field.required placeholder=field.placeholder /> }.into_any()
                                    } else {
                                        view! {
                                            <TextField
                                                name=format!("f{i}")
                                                required=field.required
                                                input_type=input_type
                                                placeholder=field.placeholder
                                            />
                                        }
                                            .into_any()
                                    }}
                                </label>
                            }
                        })
                        .collect_view()}
                    <Button class="mt-2 h-10 w-full">
                        <Text block=block path="button_label" value=button_label />
                    </Button>
                    {(!note.is_empty())
                        .then(|| {
                            view! {
                                <p class="text-center text-xs text-muted-foreground">
                                    <Text block=block path="note" value=note />
                                </p>
                            }
                        })}
                </BlockForm>
            </Container>
        </Section>
    }
}
