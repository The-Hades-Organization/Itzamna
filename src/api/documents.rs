//! Server functions that persist documents.
//!
//! None of them touches the database directly. They ask the request for its
//! [`Pages`](crate::server::Pages), and that type is the only way to a page: it
//! adds the owner to every query.

use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use pb_model::{Document, Locale};
use serde::{Deserialize, Serialize};

use super::ApiError;
use super::account::Viewer;
#[cfg(feature = "ssr")]
use super::request::{access, fail};

/// One entry in the list of pages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentSummary {
    pub id: String,
    pub name: String,
    pub updated_at: String,
}

/// The document open in the editor, with the id it is saved under.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenDocument {
    pub id: String,
    pub doc: Document,
    /// Version of the page on the server. Empty for one that is not there.
    pub updated_at: String,
}

/// Where a save ended up.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub id: String,
    pub updated_at: String,
}

/// Whether the server takes images from whoever is editing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Uploads {
    Allowed {
        max_kb: u32,
    },
    /// It does, but only from an account.
    NeedAccount,
    Off,
}

/// What the editor starts with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub viewer: Viewer,
    pub page: OpenDocument,
    pub uploads: Uploads,
    /// `false` when the page is a starter that is stored nowhere. Its id only
    /// serves the browser, until the first save.
    pub saved: bool,
}

/// Lists the most recently updated pages. Without an account there are none.
#[server(name = ListDocuments, prefix = "/api")]
pub async fn list_documents() -> Result<Vec<DocumentSummary>, ApiError> {
    match access()?.pages() {
        Ok(pages) => pages.list().await.map_err(fail),
        Err(_) => Ok(Vec::new()),
    }
}

/// Opens the most recent page, or a starter one in `locale` if there is none.
///
/// It runs on the server during SSR, so the editor renders the right document on
/// the first paint instead of flashing a placeholder.
#[server(name = OpenLatest, prefix = "/api")]
pub async fn open_latest(locale: Locale) -> Result<Session, ApiError> {
    access()?.open_latest(locale).await.map_err(fail)
}

#[server(name = LoadDocument, prefix = "/api")]
pub async fn load_document(id: String) -> Result<OpenDocument, ApiError> {
    let found = access()?.find(&id).await.map_err(fail)?;
    found.ok_or_else(|| fail(ApiError::NotFound))
}

/// Saves a page that exists.
///
/// Here and in the functions below, `account` is the one the editor was loaded for.
/// If the request comes from another, it is refused.
///
/// `input = Json` is not optional: the default server function encoding is
/// form-urlencoded, which serializes `bool` as the string `"true"` and then
/// cannot deserialize the `Document`, whose `theme.dark` and `navbar.sticky` are
/// nested booleans.
#[server(name = SaveDocument, prefix = "/api", input = Json)]
pub async fn save_document(
    id: String,
    doc: Document,
    account: Option<String>,
) -> Result<Saved, ApiError> {
    let access = access()?;
    let pages = access.pages_of(account.as_deref()).map_err(fail)?;
    pages.save(&id, &doc).await.map_err(fail)
}

/// Stores the starter page of an account at its first edit. `draft` is the id it
/// has in the browser; repeating the call saves the same page again.
#[server(name = SaveNewDocument, prefix = "/api", input = Json)]
pub async fn save_new_document(
    draft: String,
    doc: Document,
    account: Option<String>,
) -> Result<Saved, ApiError> {
    let access = access()?;
    let pages = access.pages_of(account.as_deref()).map_err(fail)?;
    pages.save_new(&draft, &doc).await.map_err(fail)
}

/// Stores what the browser kept while it could not save, without overwriting
/// anything newer than `base`.
#[server(name = RecoverDocument, prefix = "/api", input = Json)]
pub async fn recover_document(
    id: String,
    base: Option<String>,
    doc: Document,
    account: Option<String>,
) -> Result<Saved, ApiError> {
    let access = access()?;
    let pages = access.pages_of(account.as_deref()).map_err(fail)?;
    let recovered = pages.recover(&id, base.as_deref(), &doc).await;
    recovered.map_err(fail)
}

/// Creates a page with the starter content of `locale`.
#[server(name = CreateDocument, prefix = "/api")]
pub async fn create_document(name: String, locale: Locale) -> Result<OpenDocument, ApiError> {
    let access = access()?;
    let pages = access.pages().map_err(fail)?;
    let mut doc = Document::starter_in(locale);
    doc.name = name;
    let Saved { id, updated_at } = pages.create(&doc).await.map_err(fail)?;
    Ok(OpenDocument {
        id,
        doc,
        updated_at,
    })
}

#[server(name = DeleteDocument, prefix = "/api")]
pub async fn delete_document(id: String, account: Option<String>) -> Result<(), ApiError> {
    let access = access()?;
    let pages = access.pages_of(account.as_deref()).map_err(fail)?;
    pages.delete(&id).await.map_err(fail)
}
