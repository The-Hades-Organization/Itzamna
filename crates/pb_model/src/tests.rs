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
    assert_ne!(fresh, removed, "id removido nao pode ser reaproveitado");
    assert_eq!(ids(&doc), vec![1, 3, 4]);
}

#[test]
fn move_to_forward_accounts_for_own_removal() {
    // [1,2,3,4]; mover o bloco 1 para a posicao de insercao 3 deve deixar
    // [2,3,1,4] — nao [2,1,3,4], que seria o resultado de esquecer o ajuste.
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
    doc.move_to(BlockId(2), 1); // ja' esta' no indice 1
    doc.move_to(BlockId(2), 2); // posicao de insercao logo depois de si mesmo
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
        assert_eq!(props, back, "falha no round-trip de {}", kind.slug());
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
    // a primaria escura e' clareada e dessaturada em relacao a clara
    assert!(css.contains("--primary: oklch(65.00% 0.1530 285.00)"));
}

#[test]
fn canvas_theme_is_scoped_so_it_cannot_leak_into_the_builder_ui() {
    let css = Theme::default().to_css(".pb-canvas");
    assert!(css.contains(".pb-canvas {"));
    assert!(css.contains(".pb-canvas.dark {"));
    assert!(!css.contains(":root"));
}

/* ------------------------- enderecamento de texto -------------------------- */

/// Todo caminho que os blocos usam para edicao inline. Se um bloco emitir um
/// caminho fora desta lista, a edicao silenciosamente nao aplica — entao a lista
/// e' o contrato entre `pb_blocks` e o modelo.
fn editable_paths(kind: BlockKind) -> Vec<&'static str> {
    match kind {
        BlockKind::Navbar => vec!["brand", "cta.label", "cta.href", "links.0.label", "links.2.href"],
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
                "{}: set_text falhou em `{path}`",
                kind.slug()
            );
            assert_eq!(
                props.get_text(path),
                Some(marker.as_str()),
                "{}: get_text divergiu em `{path}`",
                kind.slug()
            );
        }
    }
}

#[test]
fn unknown_paths_are_rejected_instead_of_panicking() {
    for kind in BlockKind::ALL {
        let mut props = kind.default_props();
        for bad in ["nao_existe", "items.999.title", "items.abc.title", "", "title.extra"] {
            assert!(
                !props.set_text(bad, "x".into()),
                "{}: `{bad}` deveria ser rejeitado",
                kind.slug()
            );
            assert_eq!(props.get_text(bad), None, "{}: `{bad}` nao deveria resolver", kind.slug());
        }
    }
}

#[test]
fn optional_link_edit_is_a_noop_when_the_link_is_absent() {
    let mut props = BlockProps::Cta(CtaProps {
        secondary_cta: None,
        ..CtaProps::default()
    });
    assert!(!props.set_text("secondary_cta.label", "x".into()));
}

#[test]
fn set_text_does_not_disturb_neighbours() {
    let mut props = BlockKind::Features.default_props();
    let before = props.get_text("items.1.title").unwrap().to_string();
    props.set_text("items.0.title", "mudado".into());
    assert_eq!(props.get_text("items.0.title"), Some("mudado"));
    assert_eq!(props.get_text("items.1.title"), Some(before.as_str()));
}
