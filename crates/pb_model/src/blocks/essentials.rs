//! Essential blocks: navbar, hero, features, CTA and footer.

use serde::{Deserialize, Serialize};

use super::common::{Align, Columns, IconName, Link};

/* ---------------------------------- navbar --------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavbarVariant {
    Simple,
    WithCta,
}

impl NavbarVariant {
    pub const ALL: [Self; 2] = [Self::Simple, Self::WithCta];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NavbarProps {
    pub variant: NavbarVariant,
    pub brand: String,
    pub logo_url: Option<String>,
    pub links: Vec<Link>,
    pub cta: Link,
    pub sticky: bool,
}

/* ----------------------------------- hero ---------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeroVariant {
    /// Centered text, no image.
    Centered,
    /// Text on the left, image on the right.
    Split,
    /// Centered, with a badge above the title.
    WithEyebrow,
}

impl HeroVariant {
    pub const ALL: [Self; 3] = [Self::Centered, Self::Split, Self::WithEyebrow];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeroProps {
    pub variant: HeroVariant,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub primary_cta: Link,
    pub secondary_cta: Option<Link>,
    pub image_url: Option<String>,
    pub align: Align,
}

/* --------------------------------- features -------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureItem {
    pub icon: IconName,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeaturesProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub items: Vec<FeatureItem>,
}

/* ------------------------------------ cta ---------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CtaVariant {
    /// Full-width band in the brand color.
    Band,
    /// Card centered over the page background.
    Card,
}

impl CtaVariant {
    pub const ALL: [Self; 2] = [Self::Band, Self::Card];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CtaProps {
    pub variant: CtaVariant,
    pub title: String,
    pub subtitle: String,
    pub primary_cta: Link,
    pub secondary_cta: Option<Link>,
}

/* ---------------------------------- footer --------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FooterVariant {
    Columns,
    Minimal,
}

impl FooterVariant {
    pub const ALL: [Self; 2] = [Self::Columns, Self::Minimal];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FooterColumn {
    pub title: String,
    pub links: Vec<Link>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FooterProps {
    pub variant: FooterVariant,
    pub brand: String,
    pub tagline: String,
    pub columns: Vec<FooterColumn>,
    pub copyright: String,
}
