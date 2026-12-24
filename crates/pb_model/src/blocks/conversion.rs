//! Conversion blocks: pricing, email capture and contact form.
//!
//! The two form blocks are *visual*. They render the fields with the right look
//! and submit nothing — the exported page stays static, and wiring up a real
//! destination is a decision for whoever publishes it, not for the builder.

use serde::{Deserialize, Serialize};

use super::common::Link;

/* ---------------------------------- pricing ---------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PricingPlan {
    pub name: String,
    /// Spelled out ("$19", "Contact us") instead of a number: the price on a
    /// landing page is marketing text, not arithmetic.
    pub price: String,
    pub period: String,
    pub description: String,
    pub features: Vec<String>,
    pub cta: Link,
    /// Highlights the plan with a frame and a shadow. Keeping at most one is the
    /// editor's responsibility — but nothing breaks if there are two.
    pub highlight: bool,
    pub badge: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PricingProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub plans: Vec<PricingPlan>,
    pub note: String,
}

/* ------------------------------- newsletter --------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NewsletterVariant {
    /// Full-width band, with an accent background.
    Band,
    /// Card centered over the page background.
    Card,
}

impl NewsletterVariant {
    pub const ALL: [Self; 2] = [Self::Band, Self::Card];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewsletterProps {
    pub variant: NewsletterVariant,
    pub title: String,
    pub subtitle: String,
    pub placeholder: String,
    pub button_label: String,
    pub note: String,
}

/* ----------------------------- contact form ----------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Text,
    Email,
    Phone,
    LongText,
}

impl FieldKind {
    /// Value of the `type` attribute. `LongText` becomes a `<textarea>` and does
    /// not use this.
    pub fn input_type(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Phone => "tel",
            Self::LongText => "text",
        }
    }
    pub const ALL: [Self; 4] = [Self::Text, Self::Email, Self::Phone, Self::LongText];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormField {
    pub label: String,
    pub placeholder: String,
    pub kind: FieldKind,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContactFormProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub fields: Vec<FormField>,
    pub button_label: String,
    pub note: String,
}
