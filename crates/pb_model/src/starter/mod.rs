//! What a new page and a new block contain before anyone types anything.
//!
//! Each language is a whole file rather than a table of strings, so its copy
//! reads top to bottom as a page and can be written for its readers instead of
//! translated word by word. The compiler requires every language to cover every
//! [`BlockKind`]; the tests require them all to share the same structure.

mod en;
mod pt_br;

use crate::blocks::{BlockKind, BlockProps};
use crate::locale::Locale;

pub(crate) fn block(locale: Locale, kind: BlockKind) -> BlockProps {
    match locale {
        Locale::En => en::block(kind),
        Locale::PtBr => pt_br::block(kind),
    }
}

/// Name of the page created when the database is empty.
pub(crate) fn page_name(locale: Locale) -> &'static str {
    match locale {
        Locale::En => en::PAGE_NAME,
        Locale::PtBr => pt_br::PAGE_NAME,
    }
}
