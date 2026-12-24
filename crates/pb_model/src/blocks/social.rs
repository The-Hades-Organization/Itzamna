//! Social proof: testimonials, customer logos and team.

use serde::{Deserialize, Serialize};

use super::common::{Columns, SocialLink};

/* ------------------------------- testimonials -------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestimonialsVariant {
    /// Grid of cards.
    Grid,
    /// A single testimonial, large and centered.
    Single,
}

impl TestimonialsVariant {
    pub const ALL: [Self; 2] = [Self::Grid, Self::Single];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Testimonial {
    pub quote: String,
    pub name: String,
    pub role: String,
    pub avatar_url: Option<String>,
    /// 0 hides the stars; above that, it saturates at 5.
    pub rating: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TestimonialsProps {
    pub variant: TestimonialsVariant,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub items: Vec<Testimonial>,
}

/* ------------------------------ customer logos --------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogoItem {
    pub alt: String,
    pub image_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogoCloudProps {
    pub title: String,
    /// Desaturates the logos so the strip does not compete with the rest of the page.
    pub grayscale: bool,
    pub items: Vec<LogoItem>,
}

/* ---------------------------------- team ---------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamMember {
    pub name: String,
    pub role: String,
    pub bio: String,
    pub photo_url: Option<String>,
    pub socials: Vec<SocialLink>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub members: Vec<TeamMember>,
}
