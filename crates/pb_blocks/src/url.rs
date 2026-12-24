//! Links typed by whoever edits the page.

/// Empties URLs that would run code instead of navigating.
///
/// A document can come from anyone who reaches the editor, and a `javascript:`
/// URL in an `<iframe>` runs in the page's origin as soon as the page opens.
/// Browsers ignore control characters and spaces before the scheme, as well as
/// tabs and line breaks inside it, so the check has to ignore them too.
pub fn safe_url(url: String) -> String {
    const SCHEME: &str = "javascript:";
    let mut chars = url
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'));
    if SCHEME
        .chars()
        .all(|s| chars.next().is_some_and(|c| c.eq_ignore_ascii_case(&s)))
    {
        return String::new();
    }
    url
}

#[cfg(test)]
mod tests {
    use super::safe_url;

    #[test]
    fn script_urls_are_emptied() {
        for url in [
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "java\tscript\n:alert(1)",
        ] {
            assert_eq!(safe_url(url.into()), "", "{url:?}");
        }
    }

    #[test]
    fn ordinary_urls_are_untouched() {
        for url in [
            "#plans",
            "/a",
            "https://example.com/javascript:",
            "mailto:a@b.c",
            "",
            "java",
        ] {
            assert_eq!(safe_url(url.into()), url);
        }
    }
}
