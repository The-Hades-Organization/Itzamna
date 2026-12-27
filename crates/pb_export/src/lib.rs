//! Generation of the exported project.
//!
//! What comes out is a complete cargo-leptos + Axum project: `cargo leptos build
//! --release` and it runs. The blocks are not copied as generated markup. The zip
//! carries `pb_blocks` and `pb_model` whole, the same crates the editor uses, which
//! guarantees that the exported page is identical to the canvas: there is no second
//! implementation of the blocks to drift from the first.

mod codegen;
mod rust_literal;
mod text;

use std::io::{Cursor, Write};

use include_dir::{Dir, include_dir};
use pb_model::{Document, FontChoice};
use zip::write::SimpleFileOptions;

pub use codegen::page_rs;

/// The shared crates, embedded in the builder's binary at compile time.
static PB_MODEL: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../pb_model");
static PB_BLOCKS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../pb_blocks");

#[derive(Debug, Clone, Copy, Default)]
pub struct ExportOptions {
    /// Include the Dockerfile, docker-compose and fly.toml.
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
            Self::Zip(e) => write!(f, "could not build the zip: {e}"),
            Self::Io(e) => write!(f, "write failed: {e}"),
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

/// Every file of the project, as (path, contents) pairs.
///
/// Separate from [`export_zip`] so that the tests can write the project to a
/// directory and run `cargo check` on it.
pub fn project_files(doc: &Document, options: ExportOptions) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add =
        |path: &str, content: String| files.push((path.to_string(), content.into_bytes()));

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
    add("src/forms.rs", forms_rs(doc));

    if options.hosting {
        add("Dockerfile", DOCKERFILE.to_string());
        add(".dockerignore", DOCKERIGNORE.to_string());
        add("docker-compose.yml", COMPOSE.to_string());
        add("fly.toml", fly_toml(doc));
    }

    add("THIRD-PARTY.md", THIRD_PARTY.to_string());

    vendor(&PB_MODEL, "crates/pb_model", &mut files);
    vendor(&PB_BLOCKS, "crates/pb_blocks", &mut files);

    files
}

/// Copies an embedded crate into the project.
fn vendor(dir: &Dir<'_>, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) {
    for file in dir.files() {
        let path = file.path().to_string_lossy().replace('\\', "/");
        out.push((format!("{prefix}/{path}"), file.contents().to_vec()));
    }
    for sub in dir.dirs() {
        vendor(sub, prefix, out);
    }
}

/// Builds the zip of the project.
///
/// `images` are the uploaded images the page uses, each with the path the page asks for,
/// such as `/images/x.png`. They are taken one at a time, so that only the zip is in
/// memory and not a second copy of all of them.
pub fn export_zip(
    doc: &Document,
    options: ExportOptions,
    images: impl IntoIterator<Item = std::io::Result<(String, Vec<u8>)>>,
) -> Result<Vec<u8>, ExportError> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let root = slug(&doc.name);
    for (path, content) in project_files(doc, options) {
        writer.start_file(format!("{root}/{path}"), opts)?;
        writer.write_all(&content)?;
    }

    // Already compressed. cargo-leptos serves what is in `public` from the root.
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for image in images {
        let (path, bytes) = image?;
        writer.start_file(format!("{root}/public{path}"), stored)?;
        writer.write_all(&bytes)?;
    }

    Ok(writer.finish()?.into_inner())
}

/// Folder and project name from the page title.
///
/// Capped because file systems limit a path component to 255 bytes, and a page
/// title has no limit.
pub fn slug(name: &str) -> String {
    const MAX_LEN: usize = 60;

    let mut out = String::new();
    let mut last_dash = true;
    for ch in name.chars().flat_map(char::to_lowercase) {
        if out.len() == MAX_LEN {
            break;
        }
        let mapped = match ch {
            'a'..='z' | '0'..='9' => ch,
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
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
    if trimmed.is_empty() {
        "landing-page".to_string()
    } else {
        trimmed
    }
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
const THIRD_PARTY: &str = include_str!("templates/THIRD-PARTY.md.txt");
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
        // The dark tokens live under `.dark`, so without the class the page
        // would come out light no matter what the editor showed.
        .replace(
            "/*__DARK__*/",
            if doc.theme.dark {
                " class=\"dark\""
            } else {
                ""
            },
        )
        .replace("__LANG__", doc.lang.tag())
        .replace("__NOT_FOUND__", &format!("{:?}", text::not_found(doc.lang)))
        .replace("__TITLE__", &format!("{:?}", doc.name))
}

fn forms_rs(doc: &Document) -> String {
    let lang = doc.lang;
    include_str!("templates/forms.rs.txt")
        .replace("__LANG__", lang.tag())
        .replace("__SENT__", &format!("{:?}", text::form_sent(lang)))
        .replace(
            "__INCOMPLETE__",
            &format!("{:?}", text::form_incomplete(lang)),
        )
        .replace("__FAILED__", &format!("{:?}", text::form_failed(lang)))
        .replace("__BACK__", &format!("{:?}", text::back(lang)))
        // Last, because it has text that somebody typed.
        .replace("/*__FORMS__*/", &codegen::forms(doc))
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
        FontChoice::Inter => "\nThe Inter font is loaded from Google Fonts in `src/app.rs`.\n",
        _ => "",
    };
    include_str!("templates/README.md.txt")
        .replace("__NAME__", &doc.name)
        .replace("/*__HOSTING__*/", hosting)
        .replace("/*__FONT__*/", font_note)
}

#[cfg(test)]
mod tests;
