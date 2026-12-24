//! The few sentences the exported page shows that nobody typed in the editor.
//!
//! They follow the language of the document, not of the editor's interface: who
//! reads them is a visitor of the page.

use pb_model::Locale;

pub fn not_found(lang: Locale) -> &'static str {
    match lang {
        Locale::En => "Page not found",
        Locale::PtBr => "Página não encontrada",
    }
}

pub fn empty_page(lang: Locale) -> &'static str {
    match lang {
        Locale::En => "This page has no blocks yet.",
        Locale::PtBr => "Esta página ainda não tem blocos.",
    }
}
