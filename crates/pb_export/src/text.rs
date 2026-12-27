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

pub fn form_sent(lang: Locale) -> &'static str {
    match lang {
        Locale::En => "Thank you. Your message was sent.",
        Locale::PtBr => "Obrigado. Sua mensagem foi enviada.",
    }
}

pub fn form_incomplete(lang: Locale) -> &'static str {
    match lang {
        Locale::En => "Something is missing. Go back and check the fields.",
        Locale::PtBr => "Falta alguma coisa. Volte e confira os campos.",
    }
}

pub fn form_failed(lang: Locale) -> &'static str {
    match lang {
        Locale::En => "Your message was not sent. Try again in a few minutes.",
        Locale::PtBr => "Sua mensagem não foi enviada. Tente de novo em alguns minutos.",
    }
}

pub fn back(lang: Locale) -> &'static str {
    match lang {
        Locale::En => "Back to the page",
        Locale::PtBr => "Voltar para a página",
    }
}
