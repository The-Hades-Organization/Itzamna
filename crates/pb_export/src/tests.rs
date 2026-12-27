use super::*;
use pb_model::{BlockKind, Document, Locale};

fn paths(files: &[(String, Vec<u8>)]) -> Vec<&str> {
    files.iter().map(|(p, _)| p.as_str()).collect()
}

#[test]
fn generated_page_is_syntactically_valid_rust() {
    // Every block of the catalog, so that no literal goes unexercised.
    let mut doc = Document::blank("Test");
    for kind in BlockKind::ALL {
        doc.push(kind.default_props());
    }
    let source = page_rs(&doc);
    syn::parse_file(&source)
        .unwrap_or_else(|e| panic!("the generated page.rs is not valid Rust: {e}\n\n{source}"));
}

#[test]
fn generated_page_survives_hostile_text() {
    // Quotes, backslashes, braces and even an end of comment: everything a person
    // can type in a text field and that would break naive concatenation.
    let mut doc = Document::blank(r#"Quotes " and \ slashes"#);
    let mut props = BlockKind::Hero.default_props();
    props.set_text("title", r#"She said "hi" \ bye {} */ "#.into());
    props.set_text("subtitle", "line\nbreak\tand tab".into());
    doc.push(props);

    let source = page_rs(&doc);
    syn::parse_file(&source).expect("hostile text broke the generation");
    assert!(
        source.contains(r#"\"hi\""#),
        "the quotes should come out escaped"
    );
}

#[test]
fn empty_document_still_generates_valid_rust() {
    let source = page_rs(&Document::blank("Empty"));
    syn::parse_file(&source).expect("an empty document generated invalid Rust");
}

#[test]
fn project_has_everything_needed_to_build() {
    let doc = Document::starter();
    let files = project_files(&doc, ExportOptions { hosting: false });
    let paths = paths(&files);

    for required in [
        "Cargo.toml",
        "rust-toolchain.toml",
        "package.json",
        "style/main.css",
        "src/lib.rs",
        "src/main.rs",
        "src/app.rs",
        "src/page.rs",
        "crates/pb_model/Cargo.toml",
        "crates/pb_model/src/lib.rs",
        "crates/pb_blocks/Cargo.toml",
        "crates/pb_blocks/src/lib.rs",
        "crates/pb_blocks/src/blocks/hero.rs",
    ] {
        assert!(
            paths.contains(&required),
            "`{required}` is missing from the exported project"
        );
    }
}

#[test]
fn hosting_configs_are_opt_in() {
    let doc = Document::starter();
    let without = project_files(&doc, ExportOptions { hosting: false });
    assert!(!paths(&without).contains(&"Dockerfile"));

    let with = project_files(&doc, ExportOptions { hosting: true });
    for required in [
        "Dockerfile",
        ".dockerignore",
        "docker-compose.yml",
        "fly.toml",
    ] {
        assert!(paths(&with).contains(&required), "`{required}` is missing");
    }
}

#[test]
fn theme_reaches_the_exported_stylesheet() {
    let mut doc = Document::starter();
    doc.theme.primary = pb_model::Oklch::new(58.0, 0.15, 162.0);
    let files = project_files(&doc, ExportOptions::default());
    let css = files
        .iter()
        .find(|(p, _)| p == "style/main.css")
        .map(|(_, c)| String::from_utf8_lossy(c).to_string())
        .expect("style/main.css is missing");

    assert!(css.contains("--primary: oklch(58.00% 0.1500 162.00)"));
    assert!(css.contains(":root {"));
    assert!(css.contains(".dark {"));
}

fn text(files: &[(String, Vec<u8>)], path: &str) -> String {
    let (_, content) = files.iter().find(|(p, _)| p == path).expect(path);
    String::from_utf8(content.clone()).unwrap()
}

#[test]
fn a_dark_page_is_exported_dark() {
    let mut doc = Document::starter();
    doc.theme.dark = true;
    let app = text(&project_files(&doc, ExportOptions::default()), "src/app.rs");
    assert!(
        app.contains(r#"class="dark""#),
        "the .dark tokens would never apply"
    );

    doc.theme.dark = false;
    let app = text(&project_files(&doc, ExportOptions::default()), "src/app.rs");
    assert!(!app.contains(r#"class="dark""#));
}

#[test]
fn every_template_marker_is_replaced() {
    for hosting in [false, true] {
        for (path, content) in project_files(&Document::starter(), ExportOptions { hosting }) {
            if path.starts_with("crates/") {
                continue;
            }
            let content = String::from_utf8(content).unwrap();
            assert!(!content.contains("__"), "unreplaced marker in {path}");
        }
    }
}

#[test]
fn third_party_notices_travel_with_the_blocks() {
    let files = project_files(&Document::starter(), ExportOptions::default());
    let notices = text(&files, "THIRD-PARTY.md");
    for owner in ["Max Wells", "Lucide Icons and Contributors", "Cole Bemis"] {
        assert!(notices.contains(owner), "missing the notice of {owner}");
    }
}

#[test]
fn every_module_of_the_vendored_crates_travels() {
    // `lib.rs` declares `mod tests;`: without the file, `cargo test` and
    // `cargo fmt` fail in the exported project.
    let files = project_files(&Document::starter(), ExportOptions::default());
    assert!(paths(&files).contains(&"crates/pb_model/src/tests.rs"));
}

#[test]
fn exported_page_declares_the_language_of_the_document() {
    let text_of = |doc: &Document, path: &str| {
        project_files(doc, ExportOptions::default())
            .into_iter()
            .find(|(p, _)| p == path)
            .map(|(_, c)| String::from_utf8(c).unwrap())
            .unwrap()
    };

    for (locale, lang, not_found, empty) in [
        (
            Locale::En,
            "<html lang=\"en\">",
            "Page not found",
            "This page has no blocks yet.",
        ),
        (
            Locale::PtBr,
            "<html lang=\"pt-BR\">",
            "Página não encontrada",
            "Esta página ainda não tem blocos.",
        ),
    ] {
        let mut doc = Document::blank("Test");
        doc.lang = locale;
        let app = text_of(&doc, "src/app.rs");
        assert!(app.contains(lang), "{app}");
        assert!(app.contains(not_found), "{app}");
        assert!(
            !app.contains("__"),
            "a placeholder was left in app.rs: {app}"
        );
        assert!(text_of(&doc, "src/page.rs").contains(empty));
        syn::parse_file(&app).expect("app.rs is not valid Rust");
    }
}

#[test]
fn the_editing_machinery_does_not_travel() {
    let files = project_files(&Document::starter(), ExportOptions::default());
    // The `editable` feature is never turned on in the exported project.
    let cargo = files
        .iter()
        .find(|(p, _)| p == "Cargo.toml")
        .map(|(_, c)| String::from_utf8_lossy(c).to_string())
        .unwrap();
    assert!(
        !cargo.contains("editable"),
        "the exported project must not turn on `editable`"
    );
}

#[test]
fn slug_is_usable_as_a_folder_name() {
    assert_eq!(slug("Minha landing page"), "minha-landing-page");
    assert_eq!(slug("Integração & API 2026!"), "integracao-api-2026");
    assert_eq!(slug("Época Ñandú"), "epoca-nandu");
    assert_eq!(slug("   "), "landing-page");
    assert_eq!(slug("---"), "landing-page");
    assert_eq!(slug(&"a".repeat(500)).len(), 60);
}

#[test]
fn zip_opens_and_carries_the_project() {
    let mut doc = Document::starter();
    doc.name = "My page".into();
    let bytes =
        export_zip(&doc, ExportOptions { hosting: true }, []).expect("could not build the zip");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("invalid zip");

    let names: Vec<String> = (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().unwrap().into_owned())
        .collect();

    assert!(names.iter().all(|n| n.starts_with("my-page/")));
    assert!(names.iter().any(|n| n.ends_with("/src/page.rs")));
    assert!(names.iter().any(|n| n.ends_with("/Dockerfile")));
}

/// The test that actually proves the export: writes the project out and compiles it.
///
/// It is the only place that catches `pb_blocks` drifting from what the templates
/// declare: if a block gains a dependency and the template's `Cargo.toml` does not
/// follow, only this test notices.
///
/// Marked `#[ignore]` because it takes minutes: run it with
/// `cargo test -p pb_export -- --ignored --nocapture`.
#[test]
#[ignore = "compiles a whole Rust project; takes minutes"]
fn generated_project_compiles() {
    use std::fs;
    use std::process::Command;

    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();

    // Every block of the catalog, not just those of the starter document: this is the
    // test that catches a props literal naming a field that does not exist, which the
    // `syn::parse_file` of the other tests accepts because it is valid syntax.
    let mut doc = Document::blank("Test");
    for kind in BlockKind::ALL {
        doc.push(kind.default_props());
    }

    for (path, content) in project_files(&doc, ExportOptions { hosting: true }) {
        let full = root.join(&path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(&full, content).unwrap();
    }

    let output = Command::new("cargo")
        .args(["check", "--features", "ssr"])
        .current_dir(root)
        .output()
        .expect("could not run cargo");

    assert!(
        output.status.success(),
        "the exported project does not compile:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
