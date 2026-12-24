//! Media blocks: image gallery and video.
//!
//! Images and videos come in by URL. There is no upload in v1 — the builder has
//! no storage, and an `<img src>` pointing elsewhere works just the same on the
//! exported page.

use serde::{Deserialize, Serialize};

use super::common::{Columns, Ratio};

/* --------------------------------- gallery ---------------------------------- */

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

/* ---------------------------------- video ----------------------------------- */

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoProps {
    pub eyebrow: String,
    pub title: String,
    pub subtitle: String,
    /// *Embed* URL (`/embed/…` on YouTube, `player.vimeo.com` on Vimeo). Empty
    /// renders only the cover with the play button, which is what the canvas
    /// shows until someone pastes an address.
    pub embed_url: String,
    pub thumbnail_url: Option<String>,
    pub ratio: Ratio,
    pub caption: String,
}
