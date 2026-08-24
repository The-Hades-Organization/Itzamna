use leptos::prelude::*;
use pb_model::BlockId;
use pb_model::blocks::{NavbarProps as NavbarData, NavbarVariant};

use crate::editable::Text;
use crate::ui::{ButtonLink, ButtonSize, Container, Section};

#[component]
pub fn Navbar(block: BlockId, props: NavbarData) -> impl IntoView {
    let NavbarData { variant, brand, logo_url, links, cta, sticky } = props;

    // `sticky` fica desligado dentro do editor: uma barra grudenta atrapalharia
    // o arraste de blocos e o calculo de posicao de drop no canvas.
    let sticky_class = if sticky && !cfg!(feature = "editable") {
        "sticky top-0 z-40"
    } else {
        ""
    };

    view! {
        <Section class=format!(
            "border-b border-border bg-background/85 backdrop-blur-sm {sticky_class}",
        )>
            <Container class="flex h-16 items-center justify-between gap-6">
                <a href="#" class="flex items-center gap-2 font-semibold tracking-tight">
                    {logo_url
                        .map(|src| {
                            view! { <img src=src alt="" class="h-7 w-auto object-contain" /> }
                        })}
                    <Text block=block path="brand" value=brand />
                </a>

                <nav class="hidden items-center gap-6 @3xl:flex">
                    {links
                        .into_iter()
                        .enumerate()
                        .map(|(i, link)| {
                            view! {
                                <a
                                    href=link.href
                                    class="text-sm text-muted-foreground transition-colors hover:text-foreground"
                                >
                                    <Text
                                        block=block
                                        path=format!("links.{i}.label")
                                        value=link.label
                                    />
                                </a>
                            }
                        })
                        .collect_view()}
                </nav>

                {matches!(variant, NavbarVariant::WithCta)
                    .then(|| {
                        view! {
                            <ButtonLink href=cta.href size=ButtonSize::Sm>
                                <Text block=block path="cta.label" value=cta.label />
                            </ButtonLink>
                        }
                    })}
            </Container>
        </Section>
    }
}
