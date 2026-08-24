//! Blocos de midia: galeria de imagens e video.
//!
//! Imagens e videos entram por URL. Nao ha' upload na v1 — o builder nao tem
//! storage, e um `<img src>` apontando para fora funciona igual na pagina
//! exportada.

use serde::{Deserialize, Serialize};

use super::common::{Columns, Ratio};

/* --------------------------------- galeria ---------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GalleryItem {
    pub image_url: String,
    pub alt: String,
    pub caption: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GalleryProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    pub columns: Columns,
    pub ratio: Ratio,
    pub items: Vec<GalleryItem>,
}

impl Default for GalleryProps {
    fn default() -> Self {
        Self {
            eyebrow: String::new(),
            title: "Galeria".into(),
            subtitle: String::new(),
            columns: Columns::Three,
            ratio: Ratio::Square,
            items: (1..=6)
                .map(|i| GalleryItem {
                    image_url: String::new(),
                    alt: format!("Imagem {i}"),
                    caption: String::new(),
                })
                .collect(),
        }
    }
}

/* ---------------------------------- video ----------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    /// URL de *embed* (`/embed/…` no YouTube, `player.vimeo.com` no Vimeo).
    /// Vazio renderiza so' a capa com o botao de play, que e' o que o canvas
    /// mostra enquanto ninguem colou um endereco.
    pub embed_url: String,
    pub thumbnail_url: Option<String>,
    pub ratio: Ratio,
    pub caption: String,
}

impl Default for VideoProps {
    fn default() -> Self {
        Self {
            eyebrow: String::new(),
            title: "Veja como funciona".into(),
            subtitle: "Dois minutos, sem enrolação.".into(),
            embed_url: String::new(),
            thumbnail_url: None,
            ratio: Ratio::Video,
            caption: String::new(),
        }
    }
}
