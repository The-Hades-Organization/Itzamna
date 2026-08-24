//! Catalogo de blocos.

mod common;
mod content;
mod conversion;
mod essentials;
mod media;
mod social;

pub use common::{Align, Columns, IconName, Link, Ratio, SocialLink, SocialNetwork};
pub use content::{
    CellMark, ChecklistColumns, ChecklistProps, ComparisonCell, ComparisonProps, ComparisonRow,
    FaqItem, FaqProps, FaqVariant, FeatureTab, FeatureTabsProps, ImageSide, MAX_TABS, QuoteProps,
    RichTextProps, SplitContentProps, StatItem, StatsProps, StepItem, StepsOrientation, StepsProps,
};
pub use conversion::{
    ContactFormProps, FieldKind, FormField, NewsletterProps, NewsletterVariant, PricingPlan,
    PricingProps,
};
pub use essentials::{
    CtaProps, CtaVariant, FeatureItem, FeaturesProps, FooterColumn, FooterProps, FooterVariant,
    HeroProps, HeroVariant, NavbarProps, NavbarVariant,
};
pub use media::{GalleryItem, GalleryProps, VideoProps};
pub use social::{
    LogoCloudProps, LogoItem, TeamMember, TeamProps, Testimonial, TestimonialsProps,
    TestimonialsVariant,
};

use serde::{Deserialize, Serialize};

/// Agrupamento usado pela paleta do editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockGroup {
    Essentials,
    Content,
    Conversion,
    SocialProof,
    Media,
}

impl BlockGroup {
    pub fn label(self) -> &'static str {
        match self {
            Self::Essentials => "Essenciais",
            Self::Content => "Conteúdo",
            Self::Conversion => "Conversão",
            Self::SocialProof => "Prova social",
            Self::Media => "Mídia",
        }
    }
    pub const ALL: [Self; 5] = [
        Self::Essentials,
        Self::Content,
        Self::Conversion,
        Self::SocialProof,
        Self::Media,
    ];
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
    Comparison,
    FeatureTabs,
    Steps,
    SplitContent,
    Quote,
    Pricing,
    Newsletter,
    ContactForm,
    Testimonials,
    LogoCloud,
    Team,
    Gallery,
    Video,
}

impl BlockKind {
    pub const ALL: [Self; 22] = [
        Self::Navbar,
        Self::Hero,
        Self::Features,
        Self::Cta,
        Self::Footer,
        Self::Faq,
        Self::Checklist,
        Self::Stats,
        Self::RichText,
        Self::Comparison,
        Self::FeatureTabs,
        Self::Steps,
        Self::SplitContent,
        Self::Quote,
        Self::Pricing,
        Self::Newsletter,
        Self::ContactForm,
        Self::Testimonials,
        Self::LogoCloud,
        Self::Team,
        Self::Gallery,
        Self::Video,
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
            Self::Comparison => "comparison",
            Self::FeatureTabs => "feature_tabs",
            Self::Steps => "steps",
            Self::SplitContent => "split_content",
            Self::Quote => "quote",
            Self::Pricing => "pricing",
            Self::Newsletter => "newsletter",
            Self::ContactForm => "contact_form",
            Self::Testimonials => "testimonials",
            Self::LogoCloud => "logo_cloud",
            Self::Team => "team",
            Self::Gallery => "gallery",
            Self::Video => "video",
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
            Self::Comparison => "Comparativo",
            Self::FeatureTabs => "Abas de recursos",
            Self::Steps => "Passo a passo",
            Self::SplitContent => "Texto + imagem",
            Self::Quote => "Citação",
            Self::Pricing => "Planos",
            Self::Newsletter => "Captura de e-mail",
            Self::ContactForm => "Formulário de contato",
            Self::Testimonials => "Depoimentos",
            Self::LogoCloud => "Logos de clientes",
            Self::Team => "Equipe",
            Self::Gallery => "Galeria",
            Self::Video => "Vídeo",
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
            Self::Comparison => "Tabela de recursos por coluna",
            Self::FeatureTabs => "Abas com texto e imagem por recurso",
            Self::Steps => "Etapas numeradas de um processo",
            Self::SplitContent => "Texto de um lado, imagem do outro",
            Self::Quote => "Citação grande com autor",
            Self::Pricing => "Cards de planos com preço e CTA",
            Self::Newsletter => "Campo de e-mail e botão (visual)",
            Self::ContactForm => "Campos de contato e envio (visual)",
            Self::Testimonials => "Depoimentos com avatar e nota",
            Self::LogoCloud => "Faixa de logos de clientes",
            Self::Team => "Grade de pessoas com foto e cargo",
            Self::Gallery => "Mosaico de imagens com legenda",
            Self::Video => "Player incorporado ou capa com play",
        }
    }

    pub fn group(self) -> BlockGroup {
        match self {
            Self::Navbar | Self::Hero | Self::Features | Self::Cta | Self::Footer => {
                BlockGroup::Essentials
            }
            Self::Faq
            | Self::Checklist
            | Self::Stats
            | Self::RichText
            | Self::Comparison
            | Self::FeatureTabs
            | Self::Steps
            | Self::SplitContent
            | Self::Quote => BlockGroup::Content,
            Self::Pricing | Self::Newsletter | Self::ContactForm => BlockGroup::Conversion,
            Self::Testimonials | Self::LogoCloud | Self::Team => BlockGroup::SocialProof,
            Self::Gallery | Self::Video => BlockGroup::Media,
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
            Self::Comparison => BlockProps::Comparison(ComparisonProps::default()),
            Self::FeatureTabs => BlockProps::FeatureTabs(FeatureTabsProps::default()),
            Self::Steps => BlockProps::Steps(StepsProps::default()),
            Self::SplitContent => BlockProps::SplitContent(SplitContentProps::default()),
            Self::Quote => BlockProps::Quote(QuoteProps::default()),
            Self::Pricing => BlockProps::Pricing(PricingProps::default()),
            Self::Newsletter => BlockProps::Newsletter(NewsletterProps::default()),
            Self::ContactForm => BlockProps::ContactForm(ContactFormProps::default()),
            Self::Testimonials => BlockProps::Testimonials(TestimonialsProps::default()),
            Self::LogoCloud => BlockProps::LogoCloud(LogoCloudProps::default()),
            Self::Team => BlockProps::Team(TeamProps::default()),
            Self::Gallery => BlockProps::Gallery(GalleryProps::default()),
            Self::Video => BlockProps::Video(VideoProps::default()),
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
    Comparison(ComparisonProps),
    FeatureTabs(FeatureTabsProps),
    Steps(StepsProps),
    SplitContent(SplitContentProps),
    Quote(QuoteProps),
    Pricing(PricingProps),
    Newsletter(NewsletterProps),
    ContactForm(ContactFormProps),
    Testimonials(TestimonialsProps),
    LogoCloud(LogoCloudProps),
    Team(TeamProps),
    Gallery(GalleryProps),
    Video(VideoProps),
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
            Self::Comparison(_) => BlockKind::Comparison,
            Self::FeatureTabs(_) => BlockKind::FeatureTabs,
            Self::Steps(_) => BlockKind::Steps,
            Self::SplitContent(_) => BlockKind::SplitContent,
            Self::Quote(_) => BlockKind::Quote,
            Self::Pricing(_) => BlockKind::Pricing,
            Self::Newsletter(_) => BlockKind::Newsletter,
            Self::ContactForm(_) => BlockKind::ContactForm,
            Self::Testimonials(_) => BlockKind::Testimonials,
            Self::LogoCloud(_) => BlockKind::LogoCloud,
            Self::Team(_) => BlockKind::Team,
            Self::Gallery(_) => BlockKind::Gallery,
            Self::Video(_) => BlockKind::Video,
        }
    }
}
