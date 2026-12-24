//! Content blocks: FAQ, checklist, stats, free text, comparison, tabs and steps.

use serde::{Deserialize, Serialize};

use super::common::{Align, Columns, IconName, Link, Ratio};

/* ------------------------------------ faq ---------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaqVariant {
    /// Items separated by a line, with no frame.
    Plain,
    /// Each item inside a card.
    Card,
}

impl FaqVariant {
    pub const ALL: [Self; 2] = [Self::Plain, Self::Card];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqItem {
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaqProps {
    pub variant: FaqVariant,
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub items: Vec<FaqItem>,
}

/* --------------------------------- checklist -------------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChecklistColumns {
    One,
    Two,
}

impl ChecklistColumns {
    pub fn count(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
        }
    }
    pub const ALL: [Self; 2] = [Self::One, Self::Two];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChecklistProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub icon: IconName,
    pub columns: ChecklistColumns,
    pub items: Vec<String>,
}

/* ----------------------------------- stats ---------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatItem {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatsProps {
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub items: Vec<StatItem>,
}

/* --------------------------------- rich text -------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RichTextProps {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub align: Align,
}

/* -------------------------------- comparison ------------------------------- */

/// What a table cell shows.
///
/// `Text` uses the cell's `text` field; the other three draw a symbol and ignore
/// the text. Keeping mark and text apart — instead of `Yes | Text(String)` —
/// leaves the enum without data, which is what the codegen can emit on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellMark {
    Yes,
    No,
    Partial,
    Text,
}

impl CellMark {
    pub const ALL: [Self; 4] = [Self::Yes, Self::No, Self::Partial, Self::Text];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonCell {
    pub mark: CellMark,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonRow {
    pub label: String,
    /// One cell per column. Columns without a matching cell come out empty — the
    /// renderer does not assume that the lengths agree.
    pub cells: Vec<ComparisonCell>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Vec<String>,
    /// Index of the highlighted column. Out of range, none is highlighted.
    pub highlight: usize,
    pub rows: Vec<ComparisonRow>,
    pub note: String,
}

/* ------------------------------ feature tabs ---------------------------- */

/// Maximum number of tabs.
///
/// The limit exists because of Tailwind: the tabs switch with pure CSS, using
/// `peer/tabN` and `peer-checked/tabN:`, and the Tailwind scanner only sees
/// classes written literally in the source. Each possible tab needs its classes
/// written by hand — hence the ceiling.
pub const MAX_TABS: usize = 5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureTab {
    pub label: String,
    pub title: String,
    pub description: String,
    pub bullets: Vec<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureTabsProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub tabs: Vec<FeatureTab>,
}

/* -------------------------------- steps ----------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepsOrientation {
    /// Stacked steps, joined by a vertical line.
    Vertical,
    /// Steps side by side. They stack again on narrow screens.
    Horizontal,
}

impl StepsOrientation {
    pub const ALL: [Self; 2] = [Self::Vertical, Self::Horizontal];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepItem {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepsProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub orientation: StepsOrientation,
    pub items: Vec<StepItem>,
}

/* ------------------------------- text + image ----------------------------- */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageSide {
    Left,
    Right,
}

impl ImageSide {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplitContentProps {
    pub eyebrow: String,
    pub title: String,
    pub paragraphs: Vec<String>,
    pub bullets: Vec<String>,
    pub image_url: Option<String>,
    pub image_alt: String,
    pub image_side: ImageSide,
    pub ratio: Ratio,
    pub cta: Option<Link>,
}

/* ----------------------------- pull quote -------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuoteProps {
    pub quote: String,
    pub author: String,
    pub role: String,
    pub avatar_url: Option<String>,
}
