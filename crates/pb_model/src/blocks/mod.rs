//! Catalogo de blocos.

mod common;
mod content;
mod essentials;

pub use common::{Align, Columns, IconName, Link};
pub use content::{
    ChecklistColumns, ChecklistProps, FaqItem, FaqProps, FaqVariant, RichTextProps, StatItem,
    StatsProps,
};
pub use essentials::{
    CtaProps, CtaVariant, FeatureItem, FeaturesProps, FooterColumn, FooterProps, FooterVariant,
    HeroProps, HeroVariant, NavbarProps, NavbarVariant,
};

use serde::{Deserialize, Serialize};

/// Agrupamento usado pela paleta do editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockGroup {
    Essentials,
    Content,
}

impl BlockGroup {
    pub fn label(self) -> &'static str {
        match self {
            Self::Essentials => "Essenciais",
            Self::Content => "Conteúdo",
        }
    }
    pub const ALL: [Self; 2] = [Self::Essentials, Self::Content];
}

/// O *tipo* de um bloco, sem os dados. E' o que a paleta lista e o que o
/// `dataTransfer` do drag-and-drop carrega.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlockKind {
    Navbar,
    Hero,
    Features,
    Cta,
    Footer,
    Faq,
    Checklist,
    Stats,
    RichText,
}

impl BlockKind {
    pub const ALL: [Self; 9] = [
        Self::Navbar,
        Self::Hero,
        Self::Features,
        Self::Cta,
        Self::Footer,
        Self::Faq,
        Self::Checklist,
        Self::Stats,
        Self::RichText,
    ];

    /// Identificador estavel usado no `dataTransfer` do arraste e na persistencia.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Navbar => "navbar",
            Self::Hero => "hero",
            Self::Features => "features",
            Self::Cta => "cta",
            Self::Footer => "footer",
            Self::Faq => "faq",
            Self::Checklist => "checklist",
            Self::Stats => "stats",
            Self::RichText => "rich_text",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.slug() == slug)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Navbar => "Navegação",
            Self::Hero => "Hero",
            Self::Features => "Benefícios",
            Self::Cta => "Chamada para ação",
            Self::Footer => "Rodapé",
            Self::Faq => "Perguntas frequentes",
            Self::Checklist => "Lista de itens",
            Self::Stats => "Números",
            Self::RichText => "Texto",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Navbar => "Barra superior com logo, links e CTA",
            Self::Hero => "Primeira dobra: título, subtítulo e ação",
            Self::Features => "Grade de benefícios com ícone",
            Self::Cta => "Faixa de conversão",
            Self::Footer => "Rodapé com colunas de links",
            Self::Faq => "Accordion de perguntas e respostas",
            Self::Checklist => "Lista com marcadores de check",
            Self::Stats => "Métricas em destaque",
            Self::RichText => "Bloco de texto corrido",
        }
    }

    pub fn group(self) -> BlockGroup {
        match self {
            Self::Navbar | Self::Hero | Self::Features | Self::Cta | Self::Footer => {
                BlockGroup::Essentials
            }
            Self::Faq | Self::Checklist | Self::Stats | Self::RichText => BlockGroup::Content,
        }
    }

    /// Props iniciais ao soltar o bloco no canvas, ja' com copy em pt-BR.
    pub fn default_props(self) -> BlockProps {
        match self {
            Self::Navbar => BlockProps::Navbar(NavbarProps::default()),
            Self::Hero => BlockProps::Hero(HeroProps::default()),
            Self::Features => BlockProps::Features(FeaturesProps::default()),
            Self::Cta => BlockProps::Cta(CtaProps::default()),
            Self::Footer => BlockProps::Footer(FooterProps::default()),
            Self::Faq => BlockProps::Faq(FaqProps::default()),
            Self::Checklist => BlockProps::Checklist(ChecklistProps::default()),
            Self::Stats => BlockProps::Stats(StatsProps::default()),
            Self::RichText => BlockProps::RichText(RichTextProps::default()),
        }
    }
}

/// Os dados de um bloco.
///
/// Tipado por variante em vez de `HashMap<String, Value>`: o painel de
/// propriedades e o codegen ganham checagem do compilador, ao custo de um
/// `match` por bloco em cada um dos tres lugares que percorrem o catalogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockProps {
    Navbar(NavbarProps),
    Hero(HeroProps),
    Features(FeaturesProps),
    Cta(CtaProps),
    Footer(FooterProps),
    Faq(FaqProps),
    Checklist(ChecklistProps),
    Stats(StatsProps),
    RichText(RichTextProps),
}

impl BlockProps {
    pub fn kind(&self) -> BlockKind {
        match self {
            Self::Navbar(_) => BlockKind::Navbar,
            Self::Hero(_) => BlockKind::Hero,
            Self::Features(_) => BlockKind::Features,
            Self::Cta(_) => BlockKind::Cta,
            Self::Footer(_) => BlockKind::Footer,
            Self::Faq(_) => BlockKind::Faq,
            Self::Checklist(_) => BlockKind::Checklist,
            Self::Stats(_) => BlockKind::Stats,
            Self::RichText(_) => BlockKind::RichText,
        }
    }
}
