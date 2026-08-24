//! Geracao do projeto exportado.
//!
//! O projeto que sai daqui e' um cargo-leptos + Axum completo: `cargo leptos
//! build --release` e ele sobe. Os blocos nao sao copiados como markup gerado —
//! o zip leva `pb_blocks` e `pb_model` inteiros, os mesmos crates que o editor
//! usa. E' o que garante que a pagina exportada seja identica a' do canvas: nao
//! existe uma segunda implementacao dos blocos para divergir da primeira.

mod codegen;
mod rust_literal;

use std::io::{Cursor, Write};

use include_dir::{Dir, include_dir};
use pb_model::{Document, FontChoice};
use zip::write::SimpleFileOptions;

pub use codegen::page_rs;

/// Os crates compartilhados, embutidos no binario do builder em tempo de compilacao.
static PB_MODEL: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../pb_model");
static PB_BLOCKS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../pb_blocks");

#[derive(Debug, Clone, Copy, Default)]
pub struct ExportOptions {
    /// Inclui Dockerfile, docker-compose e fly.toml.
    pub hosting: bool,
}

#[derive(Debug)]
pub enum ExportError {
    Zip(zip::result::ZipError),
    Io(std::io::Error),
}

impl std::fmt::Display for ExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Zip(e) => write!(f, "falha ao montar o zip: {e}"),
            Self::Io(e) => write!(f, "falha de escrita: {e}"),
        }
    }
}

impl std::error::Error for ExportError {}

impl From<zip::result::ZipError> for ExportError {
    fn from(e: zip::result::ZipError) -> Self {
        Self::Zip(e)
    }
}
impl From<std::io::Error> for ExportError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Todos os arquivos do projeto, como pares (caminho, conteudo).
///
/// Separado de [`export_zip`] para que os testes possam materializar o projeto
/// num diretorio e rodar `cargo check` nele.
pub fn project_files(doc: &Document, options: ExportOptions) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add = |path: &str, content: String| files.push((path.to_string(), content.into_bytes()));

    add("Cargo.toml", cargo_toml());
    add("rust-toolchain.toml", RUST_TOOLCHAIN.to_string());
    add("package.json", PACKAGE_JSON.to_string());
    add(".gitignore", GITIGNORE.to_string());
    add("README.md", readme(doc, options));
    add("style/main.css", main_css(doc));
    add("public/favicon.svg", FAVICON.to_string());
    add("src/lib.rs", SRC_LIB.to_string());
    add("src/main.rs", SRC_MAIN.to_string());
    add("src/app.rs", app_rs(doc));
    add("src/page.rs", page_rs(doc));

    if options.hosting {
        add("Dockerfile", DOCKERFILE.to_string());
        add(".dockerignore", DOCKERIGNORE.to_string());
        add("docker-compose.yml", COMPOSE.to_string());
        add("fly.toml", fly_toml(doc));
    }

    vendor(&PB_MODEL, "crates/pb_model", &mut files);
    vendor(&PB_BLOCKS, "crates/pb_blocks", &mut files);

    files
}

/// Copia um crate embutido para dentro do projeto, pulando o que so' interessa
/// ao desenvolvimento do builder.
fn vendor(dir: &Dir<'_>, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) {
    for file in dir.files() {
        push_file(file, prefix, out);
    }
    for sub in dir.dirs() {
        vendor_recursive(sub, prefix, out);
    }
}

fn vendor_recursive(dir: &Dir<'_>, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) {
    for file in dir.files() {
        push_file(file, prefix, out);
    }
    for sub in dir.dirs() {
        vendor_recursive(sub, prefix, out);
    }
}

fn push_file(file: &include_dir::File<'_>, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) {
    let path = file.path().to_string_lossy().replace('\\', "/");
    // `tests.rs` do pb_model so' exercita o modelo; nao ha' motivo para viajar.
    if path.ends_with("/tests.rs") || path == "src/tests.rs" {
        return;
    }
    out.push((format!("{prefix}/{path}"), file.contents().to_vec()));
}

/// Monta o zip do projeto.
pub fn export_zip(doc: &Document, options: ExportOptions) -> Result<Vec<u8>, ExportError> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let root = slug(&doc.name);
    for (path, content) in project_files(doc, options) {
        writer.start_file(format!("{root}/{path}"), opts)?;
        writer.write_all(&content)?;
    }

    Ok(writer.finish()?.into_inner())
}

/// Nome de pasta e de projeto a partir do titulo da pagina.
pub fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = true;
    for ch in name.chars() {
        let mapped = match ch {
            'a'..='z' | '0'..='9' => ch,
            'A'..='Z' => ch.to_ascii_lowercase(),
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            _ => '-',
        };
        if mapped == '-' {
            if last_dash {
                continue;
            }
            last_dash = true;
        } else {
            last_dash = false;
        }
        out.push(mapped);
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() { "landing-page".to_string() } else { trimmed }
}

/* --------------------------------- templates -------------------------------- */

fn cargo_toml() -> String {
    include_str!("templates/Cargo.toml.txt").to_string()
}

const RUST_TOOLCHAIN: &str = include_str!("templates/rust-toolchain.toml.txt");
const PACKAGE_JSON: &str = include_str!("templates/package.json.txt");
const GITIGNORE: &str = include_str!("templates/gitignore.txt");
const SRC_LIB: &str = include_str!("templates/lib.rs.txt");
const SRC_MAIN: &str = include_str!("templates/main.rs.txt");
const DOCKERFILE: &str = include_str!("templates/Dockerfile.txt");
const DOCKERIGNORE: &str = include_str!("templates/dockerignore.txt");
const COMPOSE: &str = include_str!("templates/docker-compose.yml.txt");
const FAVICON: &str = include_str!("templates/favicon.svg.txt");

fn main_css(doc: &Document) -> String {
    include_str!("templates/main.css.txt").replace("/*__THEME__*/", &doc.theme.to_css(":root"))
}

fn app_rs(doc: &Document) -> String {
    let fonts = match doc.theme.font.google_fonts_href() {
        Some(href) => format!(
            "\n                <link rel=\"preconnect\" href=\"https://fonts.googleapis.com\" />\n                \
             <link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin=\"\" />\n                \
             <link rel=\"stylesheet\" href=\"{href}\" />"
        ),
        None => String::new(),
    };
    include_str!("templates/app.rs.txt")
        .replace("/*__FONTS__*/", &fonts)
        .replace("__TITLE__", &format!("{:?}", doc.name))
}

fn fly_toml(doc: &Document) -> String {
    include_str!("templates/fly.toml.txt").replace("__APP__", &slug(&doc.name))
}

fn readme(doc: &Document, options: ExportOptions) -> String {
    let hosting = if options.hosting {
        include_str!("templates/readme-hosting.md.txt")
    } else {
        ""
    };
    let font_note = match doc.theme.font {
        FontChoice::Inter => "\nA fonte Inter e' carregada do Google Fonts em `src/app.rs`.\n",
        _ => "",
    };
    include_str!("templates/README.md.txt")
        .replace("__NAME__", &doc.name)
        .replace("/*__HOSTING__*/", hosting)
        .replace("/*__FONT__*/", font_note)
}

#[cfg(test)]
mod tests;
