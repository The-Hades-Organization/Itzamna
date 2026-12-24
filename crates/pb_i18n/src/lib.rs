//! The editor's interface in every supported language.
//!
//! No i18n framework: the catalog is a struct of `&'static str` and function
//! pointers, checked by the compiler and with no parser, no loader and no
//! dependency to ship in the wasm. This crate holds the strings and decides
//! which language to use; reactivity and browser access belong to the app.

mod en;
mod messages;
mod negotiate;
mod pt_br;

#[cfg(test)]
mod tests;

pub use messages::Messages;
pub use negotiate::{COOKIE, negotiate, set_cookie};
pub use pb_model::Locale;

/// The catalog of one language.
pub fn messages(locale: Locale) -> &'static Messages {
    match locale {
        Locale::En => &en::EN,
        Locale::PtBr => &pt_br::PT_BR,
    }
}
