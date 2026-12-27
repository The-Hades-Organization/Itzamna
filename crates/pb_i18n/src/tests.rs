use pb_model::Locale::{En, PtBr};
use pb_model::blocks::{BlockGroup, BlockKind};

use crate::*;

const SOURCES: [(Locale, &str); 2] = [
    (En, include_str!("en.rs")),
    (PtBr, include_str!("pt_br.rs")),
];

/// The fixed strings of a catalog, read from its source. Rust has no way to walk
/// the fields of a struct, and a hand-written list of them would be one more
/// place to forget a key.
fn fixed_texts(source: &str) -> Vec<(&str, &str)> {
    let body = source.split_once("Messages = Messages {").unwrap().1;
    let body = body.split_once("\n};").unwrap().0;
    body.lines()
        .filter_map(|line| line.trim().strip_suffix("\",")?.split_once(": \""))
        .collect()
}

#[test]
fn every_language_is_covered_by_these_tests() {
    assert_eq!(SOURCES.map(|(locale, _)| locale), Locale::ALL);
}

#[test]
fn no_text_is_blank() {
    for (locale, source) in SOURCES {
        let texts = fixed_texts(source);
        assert!(
            texts.len() > 100,
            "the catalog of {} was not parsed",
            locale.tag()
        );
        for (key, text) in texts {
            assert!(
                !text.trim().is_empty(),
                "`{key}` is blank in {}",
                locale.tag()
            );
        }
    }
}

/// The compiler catches a missing key, but not an English string pasted into
/// another language to make it compile.
#[test]
fn identical_texts_are_deliberate() {
    const SAME_IN_PORTUGUESE: &[&str] = &[
        "desktop", "tablet", "layout", "links", "logos", "add_item", "add_link", "add_logo",
    ];
    let same: Vec<&str> = fixed_texts(SOURCES[0].1)
        .into_iter()
        .zip(fixed_texts(SOURCES[1].1))
        .filter(|(en, pt)| {
            assert_eq!(
                en.0, pt.0,
                "keep the keys in the same order in every language"
            );
            en.1 == pt.1
        })
        .map(|(en, _)| en.0)
        .collect();
    assert_eq!(same, SAME_IN_PORTUGUESE);
}

#[test]
fn plurals_and_values() {
    let (en, pt) = (messages(En), messages(PtBr));
    assert_eq!((en.column_count)(1), "1 column");
    assert_eq!((en.column_count)(3), "3 columns");
    assert_eq!((pt.column_count)(1), "1 coluna");
    assert_eq!((pt.column_count)(3), "3 colunas");
    assert_eq!((en.tab_limit)(5), "Up to 5 tabs.");
    assert_eq!((pt.tab_limit)(1), "Máximo de 1 aba.");
    assert!((en.error_rate_limited)(1).ends_with("in 1 second."));
    assert!((en.error_rate_limited)(61).ends_with("in 2 minutes."));
    assert!((pt.error_rate_limited)(60).ends_with("em 1 minuto."));
    assert!((en.error_image_too_large)(2048).ends_with("is 2 MB."));
    assert!((pt.error_image_too_large)(500).ends_with("é 500 KB."));
    for locale in Locale::ALL {
        assert!((messages(locale).save_failed)("timeout").contains("timeout"));
        assert!((messages(locale).open_failed)("timeout").contains("timeout"));
    }
}

/// People and the end-to-end scripts tell blocks apart by name.
#[test]
fn block_names_are_unique_within_a_language() {
    for locale in Locale::ALL {
        let m = messages(locale);
        let mut names = BlockKind::ALL.map(m.block_name).to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), BlockKind::ALL.len(), "{}", locale.tag());
        assert!(
            BlockGroup::ALL
                .iter()
                .all(|g| !(m.block_group)(*g).is_empty())
        );
    }
}

#[test]
fn a_saved_choice_wins_over_the_browser() {
    let cookie = Some("theme=dark; itzamna_locale=pt-BR; other=1");
    assert_eq!(negotiate(cookie, Some("en-US,en;q=0.9")), PtBr);
    assert_eq!(negotiate(Some("itzamna_locale=en"), Some("pt-BR")), En);
}

#[test]
fn the_browser_wins_over_the_default() {
    assert_eq!(negotiate(None, Some("pt-BR,pt;q=0.9,en;q=0.8")), PtBr);
    assert_eq!(negotiate(None, Some("en;q=0.5, pt;q=0.8")), PtBr);
    assert_eq!(negotiate(None, Some("fr-FR, pt-PT;q=0.7, en;q=0.6")), PtBr);
    // Between equals, the first one listed.
    assert_eq!(negotiate(None, Some("en, pt")), En);
}

#[test]
fn what_cannot_be_understood_falls_through() {
    assert_eq!(negotiate(None, None), En);
    assert_eq!(negotiate(Some("itzamna_locale=xx"), Some("pt")), PtBr);
    assert_eq!(negotiate(Some("not_itzamna_locale=pt-BR"), None), En);
    for header in ["", "*", "fr", ";;,,q=", "pt;q=0", "pt;q=abc", "pt;q=NaN"] {
        assert_eq!(negotiate(None, Some(header)), En, "`{header}`");
    }
}

#[test]
fn the_cookie_reads_back() {
    for locale in Locale::ALL {
        let assignment = set_cookie(locale);
        assert_eq!(negotiate(assignment.split(';').next(), None), locale);
    }
}
