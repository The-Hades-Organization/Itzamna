//! Block catalog.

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

use crate::locale::Locale;
use crate::starter;

/// Grouping used by the editor's palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockGroup {
    Essentials,
    Content,
    Conversion,
    SocialProof,
    Media,
}

impl BlockGroup {
    pub const ALL: [Self; 5] = [
        Self::Essentials,
        Self::Content,
        Self::Conversion,
        Self::SocialProof,
        Self::Media,
    ];
}

/// The *type* of a block, without its data. It is what the palette lists and what
/// a drag from the palette carries.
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

    /// Stable identifier, matching the `kind` tag used in persistence.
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

    /// [`BlockKind::default_props_in`] in the default language.
    pub fn default_props(self) -> BlockProps {
        self.default_props_in(Locale::default())
    }

    /// Initial props when the block is dropped on the canvas, with copy already
    /// written in `locale`.
    pub fn default_props_in(self, locale: Locale) -> BlockProps {
        starter::block(locale, self)
    }
}

/// The data of a block.
///
/// Typed per variant instead of `HashMap<String, Value>`: the properties panel
/// and the codegen get compiler checks, at the cost of one `match` arm per block
/// in each of the three places that walk the catalog.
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
