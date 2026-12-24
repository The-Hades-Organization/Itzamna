//! Server functions that persist documents.

use leptos::prelude::*;
use leptos::server_fn::codec::Json;
use pb_model::{Document, Locale};
use serde::{Deserialize, Serialize};

/// One entry in the list of pages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentSummary {
    pub id: String,
    pub name: String,
    pub updated_at: String,
}

/// The document open in the editor, with the id it was saved under.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenDocument {
    pub id: String,
    pub doc: Document,
}

/// Lists the most recently updated pages, at most [`LIST_LIMIT`] of them.
#[server(name = ListDocuments, prefix = "/api")]
pub async fn list_documents() -> Result<Vec<DocumentSummary>, ServerFnError> {
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, name, updated_at FROM documents ORDER BY updated_at DESC LIMIT ?",
    )
    .bind(LIST_LIMIT)
    .fetch_all(pool())
    .await
    .map_err(internal_error)?;

    Ok(rows
        .into_iter()
        .map(|(id, name, updated_at)| DocumentSummary {
            id,
            name,
            updated_at,
        })
        .collect())
}

/// Opens the most recent page, creating a starter one in `locale` if the database
/// is empty.
///
/// It runs on the server during SSR, so the editor renders the right document on
/// the first paint instead of flashing a placeholder.
#[server(name = OpenLatest, prefix = "/api")]
pub async fn open_latest(locale: Locale) -> Result<OpenDocument, ServerFnError> {
    if let Some(open) = latest().await? {
        return Ok(open);
    }

    // The emptiness check and the insert are one statement, so two first visits
    // at the same time do not create two starter pages.
    let doc = Document::starter_in(locale);
    sqlx::query(
        "INSERT INTO documents (id, name, doc_json)
         SELECT ?, ?, ? WHERE NOT EXISTS (SELECT 1 FROM documents)",
    )
    .bind(new_id())
    .bind(&doc.name)
    .bind(encode(&doc)?)
    .execute(pool())
    .await
    .map_err(internal_error)?;

    latest()
        .await?
        .ok_or_else(|| internal_error("no stored document could be read"))
}

#[server(name = LoadDocument, prefix = "/api")]
pub async fn load_document(id: String) -> Result<OpenDocument, ServerFnError> {
    match find_document(&id).await? {
        Some(doc) => Ok(OpenDocument { id, doc }),
        None => Err(not_found()),
    }
}

/// `input = Json` is not optional: the default server function encoding is
/// form-urlencoded, which serializes `bool` as the string `"true"` and then
/// cannot deserialize the `Document`, whose `theme.dark` and `navbar.sticky` are
/// nested booleans.
#[server(name = SaveDocument, prefix = "/api", input = Json)]
pub async fn save_document(id: String, doc: Document) -> Result<(), ServerFnError> {
    let result = sqlx::query(
        "UPDATE documents SET name = ?, doc_json = ?, updated_at = datetime('now') WHERE id = ?",
    )
    .bind(&doc.name)
    .bind(encode(&doc)?)
    .bind(&id)
    .execute(pool())
    .await
    .map_err(internal_error)?;

    // Reporting success here would leave the editor saying "Saved" over work
    // that was written nowhere.
    if result.rows_affected() == 0 {
        return Err(not_found());
    }
    Ok(())
}

/// Creates a page with the starter content of `locale`.
#[server(name = CreateDocument, prefix = "/api")]
pub async fn create_document(name: String, locale: Locale) -> Result<OpenDocument, ServerFnError> {
    let mut doc = Document::starter_in(locale);
    doc.name = name;
    let id = new_id();
    sqlx::query("INSERT INTO documents (id, name, doc_json) VALUES (?, ?, ?)")
        .bind(&id)
        .bind(&doc.name)
        .bind(encode(&doc)?)
        .execute(pool())
        .await
        .map_err(internal_error)?;
    Ok(OpenDocument { id, doc })
}

#[server(name = DeleteDocument, prefix = "/api")]
pub async fn delete_document(id: String) -> Result<(), ServerFnError> {
    sqlx::query("DELETE FROM documents WHERE id = ?")
        .bind(&id)
        .execute(pool())
        .await
        .map_err(internal_error)?;
    Ok(())
}

#[cfg(feature = "ssr")]
use crate::api::db::pool;
#[cfg(feature = "ssr")]
pub use server::find_document;
#[cfg(feature = "ssr")]
use server::{LIST_LIMIT, encode, internal_error, latest, new_id, not_found};

#[cfg(feature = "ssr")]
mod server {
    use super::*;

    /// The list feeds a `<select>`, which is unusable long before this many entries.
    pub const LIST_LIMIT: i64 = 200;

    /// How many unreadable documents [`latest`] skips before giving up.
    const MAX_UNREADABLE: i64 = 20;

    pub fn new_id() -> String {
        uuid::Uuid::new_v4().to_string()
    }

    /// The stored document, or `None` if the id does not exist.
    pub async fn find_document(id: &str) -> Result<Option<Document>, ServerFnError> {
        let json: Option<String> =
            sqlx::query_scalar("SELECT doc_json FROM documents WHERE id = ?")
                .bind(id)
                .fetch_optional(pool())
                .await
                .map_err(internal_error)?;
        json.map(|json| serde_json::from_str(&json).map_err(internal_error))
            .transpose()
    }

    /// The most recently updated document that can be read.
    ///
    /// Unreadable ones are skipped: this is the only way into the editor, and one
    /// bad row must not lock everybody out of every other page.
    pub async fn latest() -> Result<Option<OpenDocument>, ServerFnError> {
        for offset in 0..MAX_UNREADABLE {
            let row: Option<(String, String)> = sqlx::query_as(
                "SELECT id, doc_json FROM documents ORDER BY updated_at DESC LIMIT 1 OFFSET ?",
            )
            .bind(offset)
            .fetch_optional(pool())
            .await
            .map_err(internal_error)?;

            let Some((id, json)) = row else {
                return Ok(None);
            };
            match serde_json::from_str(&json) {
                Ok(doc) => return Ok(Some(OpenDocument { id, doc })),
                Err(e) => leptos::logging::error!("skipping unreadable document {id}: {e}"),
            }
        }
        Ok(None)
    }

    /// Serializes a document for storage.
    ///
    /// JSON has no infinity: `serde_json` writes it as `null`, which then fails to
    /// load as a number. A theme value too large for `f32` arrives as infinity, so
    /// without this check it would be stored as a page that never opens again.
    pub fn encode(doc: &Document) -> Result<String, ServerFnError> {
        let t = &doc.theme;
        let numbers = [
            t.primary.l,
            t.primary.c,
            t.primary.h,
            t.neutral_hue,
            t.radius_rem,
        ];
        if !numbers.iter().all(|n| n.is_finite()) {
            set_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
            return Err(ServerFnError::new("theme values must be finite numbers"));
        }
        serde_json::to_string(doc).map_err(internal_error)
    }

    pub fn not_found() -> ServerFnError {
        set_status(axum::http::StatusCode::NOT_FOUND);
        ServerFnError::new("page not found")
    }

    /// Logs the cause and returns a generic error: database messages carry file
    /// paths and SQL that the client has no use for.
    pub fn internal_error(e: impl std::fmt::Display) -> ServerFnError {
        leptos::logging::error!("internal error: {e}");
        ServerFnError::new("internal server error")
    }

    fn set_status(status: axum::http::StatusCode) {
        // Absent when a server function is called outside a request, as in tests.
        if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
            response.set_status(status);
        }
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::api::db;

    /// The pool is global to the process, so the whole scenario is one test.
    #[tokio::test]
    async fn documents_round_trip_through_the_database() {
        let dir = tempfile::tempdir().unwrap();
        // The directory does not exist yet: `init` has to create it.
        let file = dir.path().join("nested/test.db");
        db::init(&format!("sqlite://{}", file.display()))
            .await
            .unwrap();

        // Two first visits at once must end up on the same starter page.
        let (a, b) = tokio::join!(open_latest(Locale::PtBr), open_latest(Locale::PtBr));
        let first = a.unwrap();
        assert_eq!(first.id, b.unwrap().id);
        assert_eq!(list_documents().await.unwrap().len(), 1);
        assert_eq!(first.doc, Document::starter_in(Locale::PtBr));

        // Saving is visible to a later load.
        let mut doc = first.doc.clone();
        doc.name = "renamed".into();
        save_document(first.id.clone(), doc.clone()).await.unwrap();
        assert_eq!(load_document(first.id.clone()).await.unwrap().doc, doc);

        // Saving to an id that does not exist is an error, not a silent no-op.
        assert!(save_document("missing".into(), doc.clone()).await.is_err());
        assert!(load_document("missing".into()).await.is_err());
        assert!(find_document("missing").await.unwrap().is_none());

        // An infinite theme value is refused and leaves the stored page intact.
        let mut broken = doc.clone();
        broken.theme.radius_rem = f32::INFINITY;
        assert!(save_document(first.id.clone(), broken).await.is_err());
        assert_eq!(load_document(first.id.clone()).await.unwrap().doc, doc);

        // An unreadable row does not lock the editor out, nor leak its cause.
        sqlx::query(
            "INSERT INTO documents (id, name, doc_json, updated_at)
             VALUES ('bad', 'bad', '{}', '9999-01-01 00:00:00')",
        )
        .execute(db::pool())
        .await
        .unwrap();
        assert_eq!(open_latest(Locale::En).await.unwrap().id, first.id);
        let error = load_document("bad".into()).await.unwrap_err().to_string();
        assert!(!error.contains("missing field"), "leaked: {error}");

        // A new page keeps the given name and starts in the given language.
        let created = create_document("new".into(), Locale::PtBr).await.unwrap();
        assert_eq!(created.doc.name, "new");
        assert_eq!(created.doc.lang, Locale::PtBr);
        assert_eq!(load_document(created.id).await.unwrap().doc, created.doc);

        let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
            .fetch_one(db::pool())
            .await
            .unwrap();
        assert_eq!(journal, "wal");

        db::close().await;
        assert!(
            !file.with_extension("db-wal").exists(),
            "the WAL was not folded back"
        );
    }
}
