use serde::{Deserialize, Serialize};

/// A language the product speaks.
///
/// It plays two independent roles: the language of the editor's interface, and
/// the language a [`Document`](crate::Document) is written in. Changing the
/// first never touches the second.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Locale {
    /// Default, and the fallback when nothing else matches.
    #[default]
    #[serde(rename = "en")]
    En,
    #[serde(rename = "pt-BR")]
    PtBr,
}

impl Locale {
    pub const ALL: [Self; 2] = [Self::En, Self::PtBr];

    /// BCP 47 tag, as used by the `lang` attribute, the cookie and the JSON.
    pub fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-BR",
        }
    }

    /// The language's name in itself, so people find theirs without having to
    /// read the current one.
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::PtBr => "Português (Brasil)",
        }
    }

    /// The supported language closest to a BCP 47 tag.
    ///
    /// Only the primary subtag counts: someone asking for `pt-PT` is better
    /// served by Brazilian Portuguese than by the English fallback.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let primary = tag.trim().split(['-', '_']).next()?;
        Self::ALL.into_iter().find(|l| {
            l.tag()
                .split('-')
                .next()
                .is_some_and(|p| p.eq_ignore_ascii_case(primary))
        })
    }
}
