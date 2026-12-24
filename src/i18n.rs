//! Connects the catalog in `pb_i18n` to the running app: which language is
//! active, how it changes, and where the choice is kept.

use leptos::prelude::*;
use pb_i18n::{Locale, Messages, messages};

/// The active interface language, shared through context.
#[derive(Clone, Copy)]
pub struct I18n {
    locale: RwSignal<Locale>,
}

impl I18n {
    /// The catalog of the active language. Reactive: whatever reads it inside a
    /// view updates when the language changes.
    pub fn t(self) -> &'static Messages {
        messages(self.locale.get())
    }

    pub fn t_untracked(self) -> &'static Messages {
        messages(self.locale.get_untracked())
    }

    /// One text of the catalog as a signal: `i18n.text(|m| m.undo)`.
    ///
    /// Takes a function pointer, not a generic closure, so that every use shares
    /// a single instance of the rendering code in the wasm.
    pub fn text(self, pick: fn(&'static Messages) -> &'static str) -> Signal<&'static str> {
        Signal::derive(move || pick(self.t()))
    }

    pub fn locale(self) -> Locale {
        self.locale.get()
    }

    pub fn locale_untracked(self) -> Locale {
        self.locale.get_untracked()
    }

    /// Changes the language of the interface and remembers it.
    ///
    /// Only the interface: the open document keeps its text and its own `lang`.
    pub fn set(self, locale: Locale) {
        remember(locale);
        self.locale.set(locale);
    }
}

pub fn provide_i18n() -> I18n {
    let i18n = I18n {
        locale: RwSignal::new(initial_locale()),
    };
    provide_context(i18n);
    i18n
}

/// Panics outside the app's tree, which can only be a programming error.
pub fn use_i18n() -> I18n {
    use_context::<I18n>().expect("I18n was not provided by the app")
}

/// The language this page starts in.
///
/// The server decides from the request and writes it to `<html lang>`; the
/// client reads it back from there. Deciding again in the browser could reach a
/// different answer, and the hydrated text would not match the one received.
pub fn initial_locale() -> Locale {
    #[cfg(feature = "ssr")]
    {
        use axum::http::header::{ACCEPT_LANGUAGE, COOKIE, HeaderName};
        use axum::http::request::Parts;

        // There is no request while the route list is being generated.
        let Some(parts) = use_context::<Parts>() else {
            return Locale::default();
        };
        let header = |name: HeaderName| parts.headers.get(name).and_then(|v| v.to_str().ok());
        pb_i18n::negotiate(header(COOKIE), header(ACCEPT_LANGUAGE))
    }
    #[cfg(not(feature = "ssr"))]
    {
        document()
            .document_element()
            .and_then(|html| html.get_attribute("lang"))
            .and_then(|lang| Locale::from_tag(&lang))
            .unwrap_or_default()
    }
}

/// Keeps `<html lang>` true for assistive technology and saves the choice where
/// the server will see it on the next request.
fn remember(locale: Locale) {
    #[cfg(feature = "hydrate")]
    {
        use leptos::wasm_bindgen::JsCast;

        let document = document();
        if let Some(html) = document.document_element() {
            let _ = html.set_attribute("lang", locale.tag());
        }
        if let Some(document) = document.dyn_ref::<web_sys::HtmlDocument>() {
            let _ = document.set_cookie(&pb_i18n::set_cookie(locale));
        }
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = locale;
}
