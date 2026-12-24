//! Which language a request gets.

use pb_model::Locale;

/// Cookie holding the language picked in the editor.
///
/// A cookie rather than `localStorage` because the server has to know the choice
/// to render the first response in it; otherwise the page would arrive in one
/// language and hydrate in another.
pub const COOKIE: &str = "itzamna_locale";

/// Saved choice, then the browser's preference, then the default.
///
/// Takes the raw `Cookie` and `Accept-Language` headers. Anything malformed or
/// unsupported is skipped: a bad header must not cost anyone the page.
pub fn negotiate(cookie: Option<&str>, accept_language: Option<&str>) -> Locale {
    cookie
        .and_then(from_cookie)
        .or_else(|| accept_language.and_then(from_accept_language))
        .unwrap_or_default()
}

/// The `document.cookie` assignment that saves a choice for a year.
pub fn set_cookie(locale: Locale) -> String {
    format!(
        "{COOKIE}={}; Path=/; Max-Age=31536000; SameSite=Lax",
        locale.tag()
    )
}

fn from_cookie(header: &str) -> Option<Locale> {
    header
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, _)| *name == COOKIE)
        .and_then(|(_, value)| Locale::from_tag(value))
}

fn from_accept_language(header: &str) -> Option<Locale> {
    let mut best: Option<(f32, Locale)> = None;
    for range in header.split(',') {
        let mut parts = range.split(';');
        let Some(locale) = parts.next().and_then(Locale::from_tag) else {
            continue;
        };
        let quality = parts
            .find_map(|p| p.trim().strip_prefix("q="))
            .map_or(1.0, |q| q.trim().parse().unwrap_or(0.0));
        // Strictly greater: between equals, the header's order is the preference.
        // `q=0` means "not acceptable" and never gets in.
        if quality > best.map_or(0.0, |(q, _)| q) {
            best = Some((quality, locale));
        }
    }
    best.map(|(_, locale)| locale)
}
