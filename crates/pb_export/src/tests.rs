use super::*;
use pb_model::{BlockKind, Document};

fn paths(files: &[(String, Vec<u8>)]) -> Vec<&str> {
    files.iter().map(|(p, _)| p.as_str()).collect()
}

#[test]
fn generated_page_is_syntactically_valid_rust() {
    // Todo bloco do catalogo, para que nenhum literal fique sem exercicio.
    let mut doc = Document::blank("Teste");
    for kind in BlockKind::ALL {
        doc.push(kind.default_props());
    }
    let source = page_rs(&doc);
    syn::parse_file(&source)
        .unwrap_or_else(|e| panic!("page.rs gerado nao e' Rust valido: {e}\n\n{source}"));
}

#[test]
fn generated_page_survives_hostile_text() {
    // Aspas, barras invertidas, chaves e o proprio fim de comentario: tudo que
    // uma pessoa pode digitar num campo de texto e quebraria concatenacao ingenua.
    let mut doc = Document::blank(r#"Aspas " e \ barras"#);
    let mut props = BlockKind::Hero.default_props();
    props.set_text("title", r#"Ela disse "oi" \ tchau {} */ "#.into());
    props.set_text("subtitle", "quebra\nde linha\te tab".into());
    doc.push(props);

    let source = page_rs(&doc);
    syn::parse_file(&source).expect("texto hostil quebrou a geracao");
    assert!(source.contains(r#"\"oi\""#), "as aspas deveriam sair escapadas");
}

#[test]
fn empty_document_still_generates_valid_rust() {
    let source = page_rs(&Document::blank("Vazia"));
    syn::parse_file(&source).expect("documento vazio gerou Rust invalido");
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
        assert!(paths.contains(&required), "faltou `{required}` no projeto exportado");
    }
}

#[test]
fn hosting_configs_are_opt_in() {
    let doc = Document::starter();
    let without = project_files(&doc, ExportOptions { hosting: false });
    assert!(!paths(&without).contains(&"Dockerfile"));

    let with = project_files(&doc, ExportOptions { hosting: true });
    for required in ["Dockerfile", ".dockerignore", "docker-compose.yml", "fly.toml"] {
        assert!(paths(&with).contains(&required), "faltou `{required}`");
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
        .expect("style/main.css ausente");

    assert!(css.contains("--primary: oklch(58.00% 0.1500 162.00)"));
    assert!(css.contains(":root {"));
    assert!(css.contains(".dark {"));
}

#[test]
fn the_editing_machinery_does_not_travel() {
    let files = project_files(&Document::starter(), ExportOptions::default());
    // A feature `editable` nunca e' ligada no projeto exportado.
    let cargo = files
        .iter()
        .find(|(p, _)| p == "Cargo.toml")
        .map(|(_, c)| String::from_utf8_lossy(c).to_string())
        .unwrap();
    assert!(!cargo.contains("editable"), "o projeto exportado nao pode ligar `editable`");
}

#[test]
fn slug_is_usable_as_a_folder_name() {
    assert_eq!(slug("Minha landing page"), "minha-landing-page");
    assert_eq!(slug("Seguros & Proteção 2026!"), "seguros-protecao-2026");
    assert_eq!(slug("   "), "landing-page");
    assert_eq!(slug("---"), "landing-page");
}

#[test]
fn zip_opens_and_carries_the_project() {
    let doc = Document::starter();
    let bytes = export_zip(&doc, ExportOptions { hosting: true }).expect("falha ao gerar o zip");
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip invalido");

    let names: Vec<String> = (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().to_string())
        .collect();

    assert!(names.iter().all(|n| n.starts_with("minha-landing-page/")));
    assert!(names.iter().any(|n| n.ends_with("/src/page.rs")));
    assert!(names.iter().any(|n| n.ends_with("/Dockerfile")));
}

/// O teste que de fato prova o export: materializa o projeto e compila.
///
/// E' o unico lugar que pega divergencia entre `pb_blocks` e o que os templates
/// declaram — se um bloco ganhar uma dependencia nova e o `Cargo.toml` do
/// template nao acompanhar, so' este teste percebe.
///
/// Marcado `#[ignore]` por levar minutos: rode com
/// `cargo test -p pb_export -- --ignored --nocapture`.
#[test]
#[ignore = "compila um projeto Rust inteiro; leva minutos"]
fn generated_project_compiles() {
    use std::fs;
    use std::process::Command;

    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();

    // Todo bloco do catalogo, e nao so' os do documento inicial: e' este teste
    // que pega um literal de props referindo campo que nao existe — coisa que o
    // `syn::parse_file` dos outros testes aprova, porque e' sintaticamente valida.
    let mut doc = Document::blank("Teste");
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
        .expect("falha ao invocar cargo");

    assert!(
        output.status.success(),
        "o projeto exportado nao compila:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
