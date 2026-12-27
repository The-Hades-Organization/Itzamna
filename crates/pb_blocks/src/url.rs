//! Addresses typed by whoever edits the page.
//!
//! Each use has a list of what it accepts, and anything else becomes empty. The blocks draw
//! an empty address as one that was never filled in.

/// The address of a link: a site, an email, a phone, or somewhere in this site.
pub fn safe_link(url: String) -> String {
    accept(url, |scheme, _| {
        matches!(scheme, "http" | "https" | "mailto" | "tel")
    })
}

/// The address of a page shown inside this one.
pub fn safe_frame(url: String) -> String {
    // The browser takes a blank address for the page that has the frame.
    if url.trim_matches(is_ignored).is_empty() {
        return String::new();
    }
    accept(url, |scheme, _| matches!(scheme, "http" | "https"))
}

/// The address of an image, which may be the image itself.
pub fn safe_image(url: String) -> String {
    accept(url, |scheme, rest| match scheme {
        "http" | "https" => true,
        "data" => rest
            .get(.."image/".len())
            .is_some_and(|kind| kind.eq_ignore_ascii_case("image/")),
        _ => false,
    })
}

/// Empties `url` if it has a scheme and `known` refuses it. `known` gets the scheme in lower
/// case and what comes after the colon.
fn accept(url: String, known: impl Fn(&str, &str) -> bool) -> String {
    // What the browser does before it looks for the scheme.
    let read: String = url
        .trim_start_matches(is_ignored)
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let Some((scheme, rest)) = read.split_once(':') else {
        return url;
    };
    let is_scheme = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    // Without one, the colon is part of a path.
    if !is_scheme || known(&scheme.to_ascii_lowercase(), rest) {
        url
    } else {
        String::new()
    }
}

/// Control characters and spaces around an address, which the browser ignores.
fn is_ignored(c: char) -> bool {
    c <= ' '
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY: [fn(String) -> String; 3] = [safe_link, safe_frame, safe_image];

    #[test]
    fn unknown_schemes_are_emptied() {
        for url in [
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "java\tscript\n:alert(1)",
            "other:thing",
            "OTHER:thing",
            "\u{0}\u{1f} other:thing",
            "\r\noth\ter\r:thing",
            "x-other+1.0:thing",
        ] {
            for safe in EVERY {
                assert_eq!(safe(url.into()), "", "{url:?}");
            }
        }
    }

    #[test]
    fn sites_and_paths_are_untouched() {
        for url in [
            "https://example.com/other:thing",
            "http://example.com",
            " HTTPS://example.com",
            "//example.com/a",
            "/a",
            "/images/a.png",
            "a/b:c",
            "?a=b:c",
            "1:2",
            "\u{a0}other:thing",
        ] {
            for safe in EVERY {
                assert_eq!(safe(url.into()), url);
            }
        }
    }

    #[test]
    fn each_use_has_its_own() {
        for url in ["", "#plans", "mailto:a@b.c", "TEL:+551199"] {
            assert_eq!(safe_link(url.into()), url);
        }
        for url in ["", "  ", "\n", "mailto:a@b.c", "tel:+551199"] {
            assert_eq!(safe_frame(url.into()), "", "{url:?}");
        }
        let image = "data:image/png;base64,AAAA";
        assert_eq!(safe_image(image.into()), image);
        for safe in [safe_link, safe_frame] {
            assert_eq!(safe(image.into()), "");
        }
        assert_eq!(safe_image("mailto:a@b.c".into()), "");
    }
}
