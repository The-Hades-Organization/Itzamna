//! Geracao do `src/page.rs` do projeto exportado.

use pb_model::{BlockProps, Document};

use crate::rust_literal::{Rust, Writer};

/// Nome do componente de `pb_blocks` que renderiza cada bloco.
fn component(props: &BlockProps) -> &'static str {
    match props {
        BlockProps::Navbar(_) => "Navbar",
        BlockProps::Hero(_) => "Hero",
        BlockProps::Features(_) => "Features",
        BlockProps::Cta(_) => "Cta",
        BlockProps::Footer(_) => "Footer",
        BlockProps::Faq(_) => "Faq",
        BlockProps::Checklist(_) => "Checklist",
        BlockProps::Stats(_) => "Stats",
        BlockProps::RichText(_) => "RichText",
        BlockProps::Comparison(_) => "Comparison",
        BlockProps::FeatureTabs(_) => "FeatureTabs",
        BlockProps::Steps(_) => "Steps",
        BlockProps::SplitContent(_) => "SplitContent",
        // O componente nao se chama `Quote`: ver o comentario em `quote.rs`.
        BlockProps::Quote(_) => "PullQuote",
        BlockProps::Pricing(_) => "Pricing",
        BlockProps::Newsletter(_) => "Newsletter",
        BlockProps::ContactForm(_) => "ContactForm",
        BlockProps::Testimonials(_) => "Testimonials",
        BlockProps::LogoCloud(_) => "LogoCloud",
        BlockProps::Team(_) => "Team",
        BlockProps::Gallery(_) => "Gallery",
        BlockProps::Video(_) => "Video",
    }
}

fn write_props(props: &BlockProps, w: &mut Writer) {
    match props {
        BlockProps::Navbar(p) => p.rust(w),
        BlockProps::Hero(p) => p.rust(w),
        BlockProps::Features(p) => p.rust(w),
        BlockProps::Cta(p) => p.rust(w),
        BlockProps::Footer(p) => p.rust(w),
        BlockProps::Faq(p) => p.rust(w),
        BlockProps::Checklist(p) => p.rust(w),
        BlockProps::Stats(p) => p.rust(w),
        BlockProps::RichText(p) => p.rust(w),
        BlockProps::Comparison(p) => p.rust(w),
        BlockProps::FeatureTabs(p) => p.rust(w),
        BlockProps::Steps(p) => p.rust(w),
        BlockProps::SplitContent(p) => p.rust(w),
        BlockProps::Quote(p) => p.rust(w),
        BlockProps::Pricing(p) => p.rust(w),
        BlockProps::Newsletter(p) => p.rust(w),
        BlockProps::ContactForm(p) => p.rust(w),
        BlockProps::Testimonials(p) => p.rust(w),
        BlockProps::LogoCloud(p) => p.rust(w),
        BlockProps::Team(p) => p.rust(w),
        BlockProps::Gallery(p) => p.rust(w),
        BlockProps::Video(p) => p.rust(w),
    }
}

/// Gera a pagina como uma arvore de componentes Leptos com props por extenso.
pub fn page_rs(doc: &Document) -> String {
    let mut used: Vec<&'static str> = doc.blocks.iter().map(|b| component(&b.props)).collect();
    used.sort_unstable();
    used.dedup();

    let mut out = String::new();
    out.push_str(
        "//! A landing page.\n\
         //!\n\
         //! Gerado pelo Page Builder — mas daqui em diante e' codigo comum: edite a\n\
         //! vontade, os blocos sao componentes normais de `pb_blocks`.\n\
         //!\n\
         //! O `block=BlockId(n)` identifica o bloco dentro da pagina. Ele so' tem\n\
         //! efeito quando `pb_blocks` e' compilado com a feature `editable`, usada\n\
         //! pelo editor; aqui e' inerte, e existe para que o mesmo componente sirva\n\
         //! aos dois lados sem duas versoes do markup.\n\n",
    );

    if used.is_empty() {
        out.push_str("use leptos::prelude::*;\n\n");
    } else {
        out.push_str("use leptos::prelude::*;\n");
        out.push_str(&format!("use pb_blocks::blocks::{{{}}};\n", used.join(", ")));
        out.push_str("use pb_model::BlockId;\n");
        out.push_str("use pb_model::blocks as model;\n\n");
    }

    out.push_str("#[component]\npub fn LandingPage() -> impl IntoView {\n    view! {\n");

    for block in &doc.blocks {
        let name = component(&block.props);
        out.push_str(&format!("        <{name}\n            block=BlockId({})\n", block.id.0));

        // As props comecam na coluna do atributo e o corpo indenta a partir dali.
        let mut w = Writer::new(3);
        write_props(&block.props, &mut w);
        let literal = w.finish();
        out.push_str("            props=");
        out.push_str(literal.trim_start());
        out.push('\n');

        out.push_str("        />\n");
    }

    if doc.blocks.is_empty() {
        out.push_str("        <p>\"Esta página ainda não tem blocos.\"</p>\n");
    }

    out.push_str("    }\n}\n");
    out
}
