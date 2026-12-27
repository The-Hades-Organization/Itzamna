use crate::blocks::CtaProps;
use crate::*;

fn doc_with(n: usize) -> Document {
    let mut doc = Document::blank("t");
    for _ in 0..n {
        doc.push(BlockKind::Hero.default_props());
    }
    doc
}

fn ids(doc: &Document) -> Vec<u64> {
    doc.blocks.iter().map(|b| b.id.0).collect()
}

#[test]
fn ids_are_unique_and_not_recycled() {
    let mut doc = doc_with(3);
    let removed = doc.blocks[1].id;
    doc.remove(removed);
    let fresh = doc.push(BlockKind::Cta.default_props());
    assert_ne!(fresh, removed, "a removed id must not be reused");
    assert_eq!(ids(&doc), vec![1, 3, 4]);
}

#[test]
fn move_to_forward_accounts_for_own_removal() {
    // [1,2,3,4]; moving block 1 to insertion position 3 must leave [2,3,1,4] —
    // not [2,1,3,4], which is what forgetting the adjustment would give.
    let mut doc = doc_with(4);
    doc.move_to(BlockId(1), 3);
    assert_eq!(ids(&doc), vec![2, 3, 1, 4]);
}

#[test]
fn move_to_backward_needs_no_adjustment() {
    let mut doc = doc_with(4);
    doc.move_to(BlockId(4), 1);
    assert_eq!(ids(&doc), vec![1, 4, 2, 3]);
}

#[test]
fn move_to_same_slot_is_a_noop() {
    let mut doc = doc_with(3);
    doc.move_to(BlockId(2), 1); // already at index 1
    doc.move_to(BlockId(2), 2); // insertion position right after itself
    assert_eq!(ids(&doc), vec![1, 2, 3]);
}

#[test]
fn move_to_end_saturates() {
    let mut doc = doc_with(3);
    doc.move_to(BlockId(1), 99);
    assert_eq!(ids(&doc), vec![2, 3, 1]);
}

#[test]
fn nudge_stops_at_the_edges() {
    let mut doc = doc_with(3);
    doc.nudge(BlockId(1), -1);
    assert_eq!(ids(&doc), vec![1, 2, 3]);
    doc.nudge(BlockId(3), 1);
    assert_eq!(ids(&doc), vec![1, 2, 3]);
    doc.nudge(BlockId(1), 1);
    assert_eq!(ids(&doc), vec![2, 1, 3]);
}

#[test]
fn duplicate_lands_right_after_the_original() {
    let mut doc = doc_with(3);
    let new_id = doc.duplicate(BlockId(2)).unwrap();
    assert_eq!(ids(&doc), vec![1, 2, new_id.0, 3]);
}

#[test]
fn document_survives_a_json_round_trip() {
    let doc = Document::starter();
    let json = serde_json::to_string(&doc).unwrap();
    let back: Document = serde_json::from_str(&json).unwrap();
    assert_eq!(doc, back);
}

#[test]
fn every_block_kind_round_trips() {
    for kind in BlockKind::ALL {
        let props = kind.default_props();
        let json = serde_json::to_string(&props).unwrap();
        let back: BlockProps = serde_json::from_str(&json).unwrap();
        assert_eq!(props, back, "round trip failed for {}", kind.slug());
        assert_eq!(back.kind(), kind);
    }
}

#[test]
fn block_kind_slugs_round_trip() {
    for kind in BlockKind::ALL {
        assert_eq!(BlockKind::from_slug(kind.slug()), Some(kind));
    }
}

#[test]
fn theme_emits_both_color_schemes() {
    let css = Theme::default().to_css(":root");
    assert!(css.contains(":root {"));
    assert!(css.contains(".dark {"));
    assert!(css.contains("--primary: oklch(55.00% 0.1800 285.00)"));
    // the dark primary is lightened and desaturated relative to the light one
    assert!(css.contains("--primary: oklch(65.00% 0.1530 285.00)"));
}

#[test]
fn canvas_theme_is_scoped_so_it_cannot_leak_into_the_builder_ui() {
    let css = Theme::default().to_css(".pb-canvas");
    assert!(css.contains(".pb-canvas {"));
    assert!(css.contains(".pb-canvas.dark {"));
    assert!(!css.contains(":root"));
}

/* ------------------------- text addressing -------------------------- */

/// Every path the blocks use for inline editing. If a block emits a path outside
/// this list, the edit silently does not apply — so the list is the contract
/// between `pb_blocks` and the model.
fn editable_paths(kind: BlockKind) -> Vec<&'static str> {
    match kind {
        BlockKind::Navbar => vec![
            "brand",
            "cta.label",
            "cta.href",
            "links.0.label",
            "links.2.href",
        ],
        BlockKind::Hero => vec![
            "eyebrow",
            "title",
            "subtitle",
            "primary_cta.label",
            "primary_cta.href",
            "secondary_cta.label",
        ],
        BlockKind::Features => vec![
            "eyebrow",
            "title",
            "subtitle",
            "items.0.title",
            "items.2.description",
        ],
        BlockKind::Cta => vec!["title", "subtitle", "primary_cta.label"],
        BlockKind::Footer => vec![
            "brand",
            "tagline",
            "copyright",
            "columns.0.title",
            "columns.1.links.0.label",
        ],
        BlockKind::Faq => vec!["eyebrow", "title", "items.0.question", "items.2.answer"],
        BlockKind::Checklist => vec!["eyebrow", "title", "subtitle", "items.0", "items.5"],
        BlockKind::Stats => vec!["title", "items.0.value", "items.2.label"],
        BlockKind::RichText => vec!["title", "paragraphs.0", "paragraphs.1"],
        BlockKind::Comparison => vec![
            "eyebrow",
            "title",
            "note",
            "columns.0",
            "columns.1",
            "rows.0.label",
            "rows.3.cells.0.text",
            "rows.3.cells.1.text",
        ],
        BlockKind::FeatureTabs => vec![
            "eyebrow",
            "title",
            "tabs.0.label",
            "tabs.0.title",
            "tabs.2.description",
            "tabs.0.bullets.1",
        ],
        BlockKind::Steps => vec!["eyebrow", "title", "items.0.title", "items.2.description"],
        BlockKind::SplitContent => vec![
            "title",
            "paragraphs.0",
            "bullets.2",
            "cta.label",
            "cta.href",
        ],
        BlockKind::Quote => vec!["quote", "author", "role"],
        BlockKind::Pricing => vec![
            "eyebrow",
            "title",
            "note",
            "plans.0.name",
            "plans.1.price",
            "plans.1.period",
            "plans.2.description",
            "plans.1.badge",
            "plans.1.features.3",
            "plans.0.cta.label",
            "plans.0.cta.href",
        ],
        BlockKind::Newsletter => {
            vec!["title", "subtitle", "placeholder", "button_label", "note"]
        }
        BlockKind::ContactForm => vec![
            "eyebrow",
            "title",
            "button_label",
            "note",
            "fields.0.label",
            "fields.3.placeholder",
        ],
        BlockKind::Testimonials => vec![
            "eyebrow",
            "title",
            "items.0.quote",
            "items.1.name",
            "items.2.role",
        ],
        BlockKind::LogoCloud => vec!["title", "items.0.alt", "items.4.alt"],
        BlockKind::Team => vec![
            "eyebrow",
            "title",
            "members.0.name",
            "members.1.role",
            "members.2.bio",
        ],
        BlockKind::Gallery => vec!["title", "items.0.alt", "items.5.caption"],
        BlockKind::Video => vec!["eyebrow", "title", "subtitle", "caption"],
    }
}

#[test]
fn every_editable_path_round_trips() {
    for kind in BlockKind::ALL {
        let mut props = kind.default_props();
        for path in editable_paths(kind) {
            let marker = format!("<{path}>");
            assert!(
                props.set_text(path, marker.clone()),
                "{}: set_text failed at `{path}`",
                kind.slug()
            );
            assert_eq!(
                props.get_text(path),
                Some(marker.as_str()),
                "{}: get_text disagreed at `{path}`",
                kind.slug()
            );
        }
    }
}

#[test]
fn unknown_paths_are_rejected_instead_of_panicking() {
    for kind in BlockKind::ALL {
        let mut props = kind.default_props();
        for bad in [
            "missing",
            "items.999.title",
            "items.abc.title",
            "",
            "title.extra",
        ] {
            assert!(
                !props.set_text(bad, "x".into()),
                "{}: `{bad}` should be rejected",
                kind.slug()
            );
            assert_eq!(
                props.get_text(bad),
                None,
                "{}: `{bad}` should not resolve",
                kind.slug()
            );
        }
    }
}

#[test]
fn optional_link_edit_is_a_noop_when_the_link_is_absent() {
    let mut props = BlockKind::Cta.default_props();
    let BlockProps::Cta(CtaProps { secondary_cta, .. }) = &mut props else {
        unreachable!()
    };
    *secondary_cta = None;
    assert!(!props.set_text("secondary_cta.label", "x".into()));
}

#[test]
fn set_text_does_not_disturb_neighbours() {
    let mut props = BlockKind::Features.default_props();
    let before = props.get_text("items.1.title").unwrap().to_string();
    props.set_text("items.0.title", "changed".into());
    assert_eq!(props.get_text("items.0.title"), Some("changed"));
    assert_eq!(props.get_text("items.1.title"), Some(before.as_str()));
}

/* -------------------------------- language --------------------------------- */

/// A document as saved before `lang` existed, written out by hand so that a
/// change to the serializer cannot silently change this fixture too.
const LEGACY_DOCUMENT: &str = r##"{
    "name": "Página antiga",
    "theme": {
        "primary": { "l": 55.0, "c": 0.18, "h": 285.0 },
        "neutral_hue": 270.0,
        "radius_rem": 0.625,
        "font": "inter",
        "dark": false
    },
    "blocks": [
        {
            "id": 1,
            "props": {
                "kind": "cta",
                "variant": "band",
                "title": "Pronto para começar?",
                "subtitle": "",
                "primary_cta": { "label": "Criar minha conta", "href": "#" },
                "secondary_cta": null
            }
        }
    ],
    "next_id": 2
}"##;

#[test]
fn documents_saved_without_a_language_open_as_portuguese() {
    let doc: Document = serde_json::from_str(LEGACY_DOCUMENT).unwrap();
    assert_eq!(doc.lang, Locale::PtBr);
    assert_eq!(doc.name, "Página antiga");
    assert_eq!(
        doc.blocks[0].props.get_text("title"),
        Some("Pronto para começar?")
    );

    // From the first save on, the language is written explicitly.
    let saved = serde_json::to_value(&doc).unwrap();
    assert_eq!(saved["lang"], "pt-BR");
    assert_eq!(saved["format"], FORMAT);
}

#[test]
fn a_page_of_a_newer_format_is_refused_by_every_way_in() {
    let mut page = serde_json::to_value(Document::starter()).unwrap();
    let newer = u64::from(FORMAT) + 1;
    page["format"] = newer.into();
    // What this version does not know about must not turn it into another error.
    page["blocks"][0]["props"]["kind"] = "from_the_future".into();
    let json = page.to_string();

    let error = Document::from_json(json.as_bytes()).unwrap_err();
    assert_eq!(error, ReadError::Newer { found: newer });
    let error = serde_json::from_str::<Document>(&json).unwrap_err();
    assert!(is_newer_format(&error.to_string()), "{error}");
}

#[test]
fn what_is_not_a_page_is_not_called_newer() {
    let mut page = serde_json::to_value(Document::starter()).unwrap();
    let mut refused = vec!["".to_string(), "[]".into(), "{}".into(), "null".into()];
    for format in ["0", "-1", "2.5", "null", "\"3\""] {
        page["format"] = serde_json::from_str(format).unwrap();
        refused.push(page.to_string());
    }
    for json in refused {
        let error = Document::from_json(json.as_bytes()).unwrap_err();
        assert!(matches!(error, ReadError::Invalid(_)), "{json}: {error}");
        assert!(!is_newer_format(&error.to_string()), "{error}");
    }
}

#[test]
fn locale_serializes_as_its_tag() {
    for locale in Locale::ALL {
        assert_eq!(serde_json::to_value(locale).unwrap(), locale.tag());
        assert_eq!(Locale::from_tag(locale.tag()), Some(locale));
    }
}

#[test]
fn tags_match_on_the_primary_subtag() {
    assert_eq!(Locale::from_tag("en-GB"), Some(Locale::En));
    assert_eq!(Locale::from_tag("PT"), Some(Locale::PtBr));
    assert_eq!(Locale::from_tag("pt-PT"), Some(Locale::PtBr));
    for unsupported in ["fr", "", "*", "ptx", "english"] {
        assert_eq!(Locale::from_tag(unsupported), None, "`{unsupported}`");
    }
}

#[test]
fn the_starter_document_carries_its_language() {
    assert_eq!(Document::starter().lang, Locale::En);
    for locale in Locale::ALL {
        assert_eq!(Document::starter_in(locale).lang, locale);
    }
}

/// Everything in the props that is not copy: which fields exist, how long the
/// lists are, numbers, booleans, and the enum choices.
fn structure(key: &str, value: &serde_json::Value) -> serde_json::Value {
    use serde_json::Value;

    const CHOICES: [&str; 10] = [
        "kind",
        "variant",
        "align",
        "columns",
        "icon",
        "mark",
        "orientation",
        "image_side",
        "ratio",
        "network",
    ];
    match value {
        // Empty stays empty: a field one language fills in and another leaves
        // blank renders a different block.
        Value::String(s) if !CHOICES.contains(&key) => Value::Bool(s.is_empty()),
        // The items of a list are not choices, even when the list shares its
        // name with one (`columns` in the comparison table).
        Value::Array(items) => items.iter().map(|v| structure("", v)).collect(),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), structure(k, v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

#[test]
fn every_language_starts_blocks_with_the_same_structure() {
    for kind in BlockKind::ALL {
        let reference = kind.default_props_in(Locale::default());
        for locale in Locale::ALL {
            let props = kind.default_props_in(locale);
            assert_eq!(props.kind(), kind, "{} in {}", kind.slug(), locale.tag());
            assert_eq!(
                structure("", &serde_json::to_value(&props).unwrap()),
                structure("", &serde_json::to_value(&reference).unwrap()),
                "{} differs in {}",
                kind.slug(),
                locale.tag()
            );
            if locale != Locale::default() {
                assert_ne!(
                    props,
                    reference,
                    "{} is untranslated in {}",
                    kind.slug(),
                    locale.tag()
                );
            }
        }
    }
}
