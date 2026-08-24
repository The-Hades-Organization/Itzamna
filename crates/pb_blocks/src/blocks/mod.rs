//! Os blocos renderizaveis.
//!
//! Cada bloco recebe o `BlockId` do seu lugar no documento — que os campos
//! editaveis usam para dizer de onde veio uma edicao — e as props por valor.

mod checklist;
mod cta;
mod faq;
mod features;
mod footer;
mod hero;
mod navbar;
mod rich_text;
mod stats;

pub use checklist::Checklist;
pub use cta::Cta;
pub use faq::Faq;
pub use features::Features;
pub use footer::Footer;
pub use hero::Hero;
pub use navbar::Navbar;
pub use rich_text::RichText;
pub use stats::Stats;

use leptos::prelude::*;
use pb_model::{BlockId, BlockProps, Document};

/// Renderiza um bloco a partir das suas props.
///
/// E' o unico ponto que conhece a correspondencia entre variante do modelo e
/// componente — o canvas do editor e a pagina exportada passam os dois por aqui,
/// o que e' o que impede o editor e o export de divergirem.
#[component]
pub fn RenderBlock(id: BlockId, props: BlockProps) -> impl IntoView {
    match props {
        BlockProps::Navbar(p) => view! { <Navbar block=id props=p /> }.into_any(),
        BlockProps::Hero(p) => view! { <Hero block=id props=p /> }.into_any(),
        BlockProps::Features(p) => view! { <Features block=id props=p /> }.into_any(),
        BlockProps::Cta(p) => view! { <Cta block=id props=p /> }.into_any(),
        BlockProps::Footer(p) => view! { <Footer block=id props=p /> }.into_any(),
        BlockProps::Faq(p) => view! { <Faq block=id props=p /> }.into_any(),
        BlockProps::Checklist(p) => view! { <Checklist block=id props=p /> }.into_any(),
        BlockProps::Stats(p) => view! { <Stats block=id props=p /> }.into_any(),
        BlockProps::RichText(p) => view! { <RichText block=id props=p /> }.into_any(),
    }
}

/// A pagina inteira, sem nenhum aparato de edicao.
///
/// E' isto que o projeto exportado renderiza.
#[component]
pub fn Page(doc: Document) -> impl IntoView {
    doc.blocks
        .into_iter()
        .map(|b| view! { <RenderBlock id=b.id props=b.props /> })
        .collect_view()
}
