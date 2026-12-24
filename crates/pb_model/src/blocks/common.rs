use serde::{Deserialize, Serialize};

/// A labeled link, used in the navbar, footer and CTAs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub label: String,
    pub href: String,
}

impl Link {
    pub fn new(label: &str, href: &str) -> Self {
        Self {
            label: label.to_string(),
            href: href.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Left,
    Center,
}

impl Align {
    pub const ALL: [Self; 2] = [Self::Left, Self::Center];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Columns {
    Two,
    Three,
    Four,
}

impl Columns {
    pub fn count(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
    pub const ALL: [Self; 3] = [Self::Two, Self::Three, Self::Four];
}

/// Icons available to the blocks.
///
/// It is a curated set instead of the whole catalog of the `icons` crate: the
/// properties panel needs a browsable list, and the codegen needs names that are
/// certain to exist in the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IconName {
    Check,
    Shield,
    Heart,
    Zap,
    Star,
    Clock,
    Users,
    MessageCircle,
    TrendingUp,
    Sparkles,
    Bell,
    Mail,
    Lock,
    Rocket,
    Target,
    ThumbsUp,
}

impl IconName {
    pub const ALL: [Self; 16] = [
        Self::Check,
        Self::Shield,
        Self::Heart,
        Self::Zap,
        Self::Star,
        Self::Clock,
        Self::Users,
        Self::MessageCircle,
        Self::TrendingUp,
        Self::Sparkles,
        Self::Bell,
        Self::Mail,
        Self::Lock,
        Self::Rocket,
        Self::Target,
        Self::ThumbsUp,
    ];
}

/// Social network of a profile link.
///
/// It is an enum, not a bare URL, because the icon drawing has to come from
/// somewhere: the team block picks the path from the network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SocialNetwork {
    Linkedin,
    Github,
    X,
    Instagram,
    Website,
}

impl SocialNetwork {
    /// Accessible name of the link. The same in every language: they are brand
    /// names, plus a word both languages share.
    pub fn label(self) -> &'static str {
        match self {
            Self::Linkedin => "LinkedIn",
            Self::Github => "GitHub",
            Self::X => "X",
            Self::Instagram => "Instagram",
            Self::Website => "Website",
        }
    }
    pub const ALL: [Self; 5] = [
        Self::Linkedin,
        Self::Github,
        Self::X,
        Self::Instagram,
        Self::Website,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialLink {
    pub network: SocialNetwork,
    pub href: String,
}

/// Aspect ratio of an image or video box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ratio {
    Square,
    Video,
    Portrait,
}

impl Ratio {
    /// The matching Tailwind class. Literal, so that the Tailwind scanner sees it.
    ///
    /// Portrait uses Tailwind v4's native fraction (`aspect-3/4`) and not the
    /// arbitrary value `aspect-[3/4]`: inside the brackets the slash is read as
    /// the modifier separator, and the class leaves the build with no rule at all.
    pub fn class(self) -> &'static str {
        match self {
            Self::Square => "aspect-square",
            Self::Video => "aspect-video",
            Self::Portrait => "aspect-3/4",
        }
    }
    pub const ALL: [Self; 3] = [Self::Square, Self::Video, Self::Portrait];
}
