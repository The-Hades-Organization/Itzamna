//! Os blocos renderizaveis.
//!
//! Cada bloco recebe o `BlockId` do seu lugar no documento — que os campos
//! editaveis usam para dizer de onde veio uma edicao — e as props por valor.

mod checklist;
mod comparison;
mod contact_form;
mod cta;
mod faq;
mod feature_tabs;
mod features;
mod footer;
mod gallery;
mod hero;
mod logo_cloud;
mod navbar;
mod newsletter;
mod pricing;
mod quote;
mod rich_text;
mod split_content;
mod stats;
mod steps;
mod team;
mod testimonials;
mod video;

pub use checklist::Checklist;
pub use comparison::Comparison;
pub use contact_form::ContactForm;
pub use cta::Cta;
pub use faq::Faq;
pub use feature_tabs::FeatureTabs;
pub use features::Features;
pub use footer::Footer;
pub use gallery::Gallery;
pub use hero::Hero;
pub use logo_cloud::LogoCloud;
pub use navbar::Navbar;
pub use newsletter::Newsletter;
pub use pricing::Pricing;
pub use quote::PullQuote;
pub use rich_text::RichText;
pub use split_content::SplitContent;
pub use stats::Stats;
pub use steps::Steps;
pub use team::Team;
pub use testimonials::Testimonials;
pub use video::Video;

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
        BlockProps::Comparison(p) => view! { <Comparison block=id props=p /> }.into_any(),
        BlockProps::FeatureTabs(p) => view! { <FeatureTabs block=id props=p /> }.into_any(),
        BlockProps::Steps(p) => view! { <Steps block=id props=p /> }.into_any(),
        BlockProps::SplitContent(p) => view! { <SplitContent block=id props=p /> }.into_any(),
        BlockProps::Quote(p) => view! { <PullQuote block=id props=p /> }.into_any(),
        BlockProps::Pricing(p) => view! { <Pricing block=id props=p /> }.into_any(),
        BlockProps::Newsletter(p) => view! { <Newsletter block=id props=p /> }.into_any(),
        BlockProps::ContactForm(p) => view! { <ContactForm block=id props=p /> }.into_any(),
        BlockProps::Testimonials(p) => view! { <Testimonials block=id props=p /> }.into_any(),
        BlockProps::LogoCloud(p) => view! { <LogoCloud block=id props=p /> }.into_any(),
        BlockProps::Team(p) => view! { <Team block=id props=p /> }.into_any(),
        BlockProps::Gallery(p) => view! { <Gallery block=id props=p /> }.into_any(),
        BlockProps::Video(p) => view! { <Video block=id props=p /> }.into_any(),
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
