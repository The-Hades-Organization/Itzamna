use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{FaqProps as FaqData, FaqVariant};

use crate::editable::Text;
use crate::icon::ChevronDown;
use crate::ui::{Container, Section, SectionHeading};

#[component]
pub fn Faq(block: BlockId, props: FaqData) -> impl IntoView {
    let FaqData {
        variant,
        eyebrow,
        title,
        subtitle,
        items,
    } = props;
    let card = matches!(variant, FaqVariant::Card);

    let item_class = if card {
        "group rounded-xl border border-border bg-card px-5 shadow-xs"
    } else {
        "group border-b border-border"
    };

    view! {
        <Section id="faq" class="bg-background py-20">
            <Container class="flex max-w-3xl flex-col gap-10">
                <SectionHeading
                    block=block
                    eyebrow=eyebrow
                    title=title
                    subtitle=subtitle
                    centered=true
                />
                <div class=if card { "flex flex-col gap-3" } else { "flex flex-col" }>
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            view! {
                                <details class=item_class open=cfg!(feature = "editable")>
                                    <summary
                                        class="flex cursor-pointer list-none items-center justify-between gap-4 py-4 text-left font-medium marker:content-none"
                                        on:click=summary_click
                                    >
                                        <Text
                                            block=block
                                            path=format!("items.{i}.question")
                                            value=item.question
                                        />
                                        <ChevronDown class="shrink-0 text-muted-foreground transition-transform duration-200 group-open:rotate-180" />
                                    </summary>
                                    <p class="pb-4 text-sm text-pretty text-muted-foreground">
                                        <Text
                                            block=block
                                            path=format!("items.{i}.answer")
                                            value=item.answer
                                        />
                                    </p>
                                </details>
                            }
                        })
                        .collect_view()}
                </div>
            </Container>
        </Section>
    }
}

/// Keeps a click that places the cursor in editable text from closing the item.
///
/// Outside the editor there is no `.pb-editable` in the DOM, so the accordion
/// behaves normally in the exported page.
fn summary_click(ev: web_sys::MouseEvent) {
    #[cfg(feature = "editable")]
    {
        use wasm_bindgen::JsCast;
        let Some(target) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        if matches!(target.closest(".pb-editable"), Ok(Some(_))) {
            ev.prevent_default();
        }
    }
    #[cfg(not(feature = "editable"))]
    let _ = ev;
}
