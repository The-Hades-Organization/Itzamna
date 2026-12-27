//! The pages of one owner.

use std::sync::Arc;

use pb_model::{Document, FORMAT, ReadError};
use sha2::{Digest, Sha256};
use sqlx::{Sqlite, SqlitePool, Transaction};
use uuid::Uuid;

use super::User;
use super::images::Sweeps;
use crate::api::ApiError;
use crate::api::documents::{DocumentSummary, OpenDocument, Saved};
use crate::server::memory::{Share, Work};

/// The list feeds a `<select>`, which is unusable long before this many entries.
const LIST_LIMIT: i64 = 200;

/// How many unreadable documents [`Pages::latest`] skips before giving up.
const MAX_UNREADABLE: i64 = 20;

/// What an account may store. The check of the rate of new pages lives here too,
/// because only the query knows whether a save creates one.
///
/// Reaching a limit refuses the write. It never deletes or cuts what is stored.
#[derive(Clone)]
pub struct Quota {
    pub max_pages: u32,
    pub max_page_bytes: usize,
    pub max_db_bytes: i64,
    pub may_create: Arc<dyn Fn() -> Result<(), ApiError> + Send + Sync>,
}

/// The pages of one owner: an account, or everybody when they are shared.
///
/// The owner is part of every query (`owner_id IS ?`, which also matches the
/// `NULL` of shared pages), so the page of somebody else is one that does not
/// exist.
#[derive(Clone)]
pub struct Pages {
    pub(super) pool: SqlitePool,
    pub(super) owner: Option<String>,
    pub(super) sweeps: Sweeps,
    /// `None` for shared pages.
    quota: Option<Quota>,
    /// Where the memory of the pages that are read is counted.
    work: Option<Work>,
}

pub(super) type Tx = Transaction<'static, Sqlite>;

impl Pages {
    pub(super) fn shared(pool: SqlitePool, sweeps: Sweeps) -> Self {
        Self {
            pool,
            owner: None,
            sweeps,
            quota: None,
            work: None,
        }
    }

    pub(super) fn owned(pool: SqlitePool, sweeps: Sweeps, user: &User, quota: Quota) -> Self {
        Self {
            pool,
            owner: Some(user.id().into()),
            sweeps,
            quota: Some(quota),
            work: None,
        }
    }

    /// The same pages, for a request that has `work` to read them.
    pub fn counted_in(self, work: Work) -> Self {
        Self {
            work: Some(work),
            ..self
        }
    }

    /// Hold it from before the query until after [`Self::read`].
    async fn turn(&self) -> Result<Option<Share>, ApiError> {
        match &self.work {
            Some(work) => work.turn().await.map(Some),
            None => Ok(None),
        }
    }

    /// Reads a stored page, once there is memory for it.
    async fn read(&self, json: &str) -> Result<Result<Document, ReadError>, ApiError> {
        let Some(work) = &self.work else {
            return Ok(Document::from_json(json.as_bytes()));
        };
        let share = work.reserve(json.as_bytes()).await?;
        let page = Document::from_json(json.as_bytes());
        if page.is_ok() {
            work.keep(share);
        }
        Ok(page)
    }

    /// The most recently updated pages, at most [`LIST_LIMIT`] of them.
    pub async fn list(&self) -> Result<Vec<DocumentSummary>, ApiError> {
        let rows: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT id, substr(name, 1, 200), updated_at FROM documents
             WHERE owner_id IS ? ORDER BY updated_at DESC LIMIT ?",
        )
        .bind(&self.owner)
        .bind(LIST_LIMIT)
        .fetch_all(&self.pool)
        .await
        .map_err(ApiError::internal)?;

        Ok(rows
            .into_iter()
            .map(|(id, name, updated_at)| DocumentSummary {
                id,
                name,
                updated_at,
            })
            .collect())
    }

    /// The most recently updated page that can be read.
    ///
    /// Unreadable ones are skipped: this is the only way into the editor, and one
    /// bad row must not lock anybody out of every other page. When nothing can be read
    /// and some page has a newer format, that is the error: opening a starter page
    /// instead would look like the pages were gone.
    pub async fn latest(&self) -> Result<Option<OpenDocument>, ApiError> {
        let mut newer = false;
        for offset in 0..MAX_UNREADABLE {
            let _turn = self.turn().await?;
            let row: Option<(String, String, String)> = sqlx::query_as(
                "SELECT id, doc_json, updated_at FROM documents
                 WHERE owner_id IS ? ORDER BY updated_at DESC LIMIT 1 OFFSET ?",
            )
            .bind(&self.owner)
            .bind(offset)
            .fetch_optional(&self.pool)
            .await
            .map_err(ApiError::internal)?;

            let Some((id, json, updated_at)) = row else {
                break;
            };
            match self.read(&json).await? {
                Ok(doc) => {
                    return Ok(Some(OpenDocument {
                        id,
                        doc,
                        updated_at,
                    }));
                }
                Err(e) => {
                    newer |= matches!(e, ReadError::Newer { .. });
                    leptos::logging::error!("skipping unreadable document {id}: {e}");
                }
            }
        }
        if newer {
            return Err(ApiError::NewerFormat);
        }
        Ok(None)
    }

    /// The most recent page, creating one from `starter` when there is none.
    pub async fn latest_or(&self, starter: &Document) -> Result<OpenDocument, ApiError> {
        if let Some(open) = self.latest().await? {
            return Ok(open);
        }

        // The emptiness check and the insert are one statement, so two first visits
        // at the same time do not create two starter pages.
        sqlx::query(
            "INSERT INTO documents (owner_id, id, name, doc_json)
             SELECT ?1, ?2, ?3, ?4
             WHERE NOT EXISTS (SELECT 1 FROM documents WHERE owner_id IS ?1)",
        )
        .bind(&self.owner)
        .bind(new_id())
        .bind(&starter.name)
        .bind(self.encode(starter)?)
        .execute(&self.pool)
        .await
        .map_err(ApiError::internal)?;

        self.latest()
            .await?
            .ok_or_else(|| ApiError::internal("no stored document could be read"))
    }

    /// The stored page, or `None` if this owner has no such page.
    pub async fn find(&self, id: &str) -> Result<Option<OpenDocument>, ApiError> {
        let _turn = self.turn().await?;
        let row: Option<(String, String)> = sqlx::query_as(
            "SELECT doc_json, updated_at FROM documents WHERE owner_id IS ? AND id = ?",
        )
        .bind(&self.owner)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(ApiError::internal)?;
        let Some((json, updated_at)) = row else {
            return Ok(None);
        };
        let doc = self.read(&json).await?.map_err(ApiError::unreadable)?;
        Ok(Some(OpenDocument {
            id: id.into(),
            doc,
            updated_at,
        }))
    }

    /// Saves a page that exists.
    ///
    /// One that does not is an error, because reporting success would leave the
    /// editor saying "Saved" over work written nowhere.
    pub async fn save(&self, id: &str, doc: &Document) -> Result<Saved, ApiError> {
        let json = self.encode(doc)?;
        let mut tx = self.begin().await?;
        let saved = self
            .update(&mut tx, id, &doc.name, &json)
            .await?
            .ok_or(ApiError::NotFound)?;
        tx.commit().await.map_err(ApiError::internal)?;
        Ok(saved)
    }

    /// Stores a page for the first time under an id derived from `draft`, the id it
    /// had in the browser. Repeating the call updates that same page, so an answer
    /// lost on the way does not leave two.
    ///
    /// Only for accounts: shared pages never start as a draft.
    pub async fn save_new(&self, draft: &str, doc: &Document) -> Result<Saved, ApiError> {
        let id = self.derived_id(draft, "")?;
        let json = self.encode(doc)?;
        let mut tx = self.begin().await?;
        let saved = match self.update(&mut tx, &id, &doc.name, &json).await? {
            Some(saved) => saved,
            None => self.insert(&mut tx, id, &doc.name, &json).await?,
        };
        tx.commit().await.map_err(ApiError::internal)?;
        Ok(saved)
    }

    /// Stores what a browser kept while it could not save: a draft made without
    /// signing in, or edits of a page whose session ended.
    ///
    /// Never overwrites. `base` is the version the edits were made on; if the page
    /// changed since then, or is gone, they become a page of their own. Calling it
    /// again with the same content finds the page of the first call.
    pub async fn recover(
        &self,
        id: &str,
        base: Option<&str>,
        doc: &Document,
    ) -> Result<Saved, ApiError> {
        let json = self.encode(doc)?;
        let by_draft = self.derived_id(id, "")?;
        // Without the format, so that it is the id that a build from before it would give.
        let format = format!("\"format\":{FORMAT},");
        let by_content = self.derived_id(id, &json.replacen(&format, "", 1))?;
        let mut tx = self.begin().await?;

        let stored: Vec<(String, String, String)> = sqlx::query_as(
            "SELECT id, updated_at, doc_json FROM documents
             WHERE owner_id IS ? AND id IN (?, ?, ?)",
        )
        .bind(&self.owner)
        .bind(&by_content)
        .bind(id)
        .bind(&by_draft)
        .fetch_all(&mut *tx)
        .await
        .map_err(ApiError::internal)?;
        // The pages are compared and not their text, which changes with the format.
        let already = stored.into_iter().find(|(id, _, json)| {
            *id == by_content || Document::from_json(json.as_bytes()).as_ref() == Ok(doc)
        });
        if let Some((id, updated_at, _)) = already {
            return Ok(Saved { id, updated_at });
        }

        let unchanged: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM documents WHERE owner_id IS ? AND id = ? AND updated_at = ?",
        )
        .bind(&self.owner)
        .bind(id)
        .bind(base)
        .fetch_optional(&mut *tx)
        .await
        .map_err(ApiError::internal)?;
        let updated = match unchanged {
            Some(_) => match self.update(&mut tx, id, &doc.name, &json).await {
                // That page stays as it is, and these edits get one of their own.
                Err(ApiError::NewerFormat) => None,
                updated => updated?,
            },
            None => None,
        };
        let saved = match updated {
            Some(saved) => saved,
            None => self.insert(&mut tx, by_content, &doc.name, &json).await?,
        };
        tx.commit().await.map_err(ApiError::internal)?;
        Ok(saved)
    }

    /// Stores a new page.
    pub async fn create(&self, doc: &Document) -> Result<Saved, ApiError> {
        let json = self.encode(doc)?;
        let mut tx = self.begin().await?;
        let saved = self.insert(&mut tx, new_id(), &doc.name, &json).await?;
        tx.commit().await.map_err(ApiError::internal)?;
        Ok(saved)
    }

    pub async fn delete(&self, id: &str) -> Result<(), ApiError> {
        let result = sqlx::query("DELETE FROM documents WHERE owner_id IS ? AND id = ?")
            .bind(&self.owner)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(ApiError::internal)?;
        if result.rows_affected() == 0 {
            return Err(ApiError::NotFound);
        }
        Ok(())
    }

    /// Takes the write lock up front, so what a limit was checked against cannot
    /// change before the write.
    async fn begin(&self) -> Result<Tx, ApiError> {
        self.pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(ApiError::internal)
    }

    /// `None` if the owner has no such page.
    async fn update(
        &self,
        tx: &mut Tx,
        id: &str,
        name: &str,
        json: &str,
    ) -> Result<Option<Saved>, ApiError> {
        let stored: Option<(i64, i64)> = sqlx::query_as(
            "SELECT length(CAST(doc_json AS BLOB)), coalesce(
                 CASE WHEN json_valid(doc_json)
                      THEN CAST(json_extract(doc_json, '$.format') AS INTEGER) END, 1)
             FROM documents WHERE owner_id IS ? AND id = ?",
        )
        .bind(&self.owner)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(ApiError::internal)?;
        let Some((size, format)) = stored else {
            return Ok(None);
        };
        // A tab from before the server went back to an older version.
        if format > i64::from(FORMAT) {
            return Err(ApiError::NewerFormat);
        }
        // A full database still takes edits that do not make it grow. Upgrading the format
        // adds a few bytes that nobody typed.
        let slack = if format < i64::from(FORMAT) { 64 } else { 0 };
        if let Some(quota) = &self.quota
            && json.len() as i64 > size + slack
        {
            check_space(tx, quota).await?;
        }
        // The date doubles as the version of the page, so each save has to move it
        // forward, even two in the same millisecond or after the clock went back.
        let updated_at: String = sqlx::query_scalar(
            "UPDATE documents SET name = ?, doc_json = ?, updated_at = max(
                 strftime('%Y-%m-%d %H:%M:%f', 'now'),
                 strftime('%Y-%m-%d %H:%M:%f', updated_at, '+0.001 seconds')
             )
             WHERE owner_id IS ? AND id = ? RETURNING updated_at",
        )
        .bind(name)
        .bind(json)
        .bind(&self.owner)
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .map_err(ApiError::internal)?;
        let id = id.into();
        Ok(Some(Saved { id, updated_at }))
    }

    async fn insert(
        &self,
        tx: &mut Tx,
        id: String,
        name: &str,
        json: &str,
    ) -> Result<Saved, ApiError> {
        if let Some(quota) = &self.quota {
            let pages: i64 =
                sqlx::query_scalar("SELECT count(*) FROM documents WHERE owner_id IS ?")
                    .bind(&self.owner)
                    .fetch_one(&mut **tx)
                    .await
                    .map_err(ApiError::internal)?;
            if pages >= i64::from(quota.max_pages) {
                return Err(ApiError::TooManyPages {
                    limit: quota.max_pages,
                });
            }
            check_space(tx, quota).await?;
            (quota.may_create)()?;
        }
        // Later than every other page of the owner, even one written in the same
        // millisecond: the newest page is the one the editor opens.
        let updated_at: String = sqlx::query_scalar(
            "INSERT INTO documents (owner_id, id, name, doc_json, updated_at)
             VALUES (?1, ?2, ?3, ?4, max(
                 strftime('%Y-%m-%d %H:%M:%f', 'now'),
                 coalesce((SELECT strftime('%Y-%m-%d %H:%M:%f', max(updated_at), '+0.001 seconds')
                           FROM documents WHERE owner_id IS ?1), '')
             )) RETURNING updated_at",
        )
        .bind(&self.owner)
        .bind(&id)
        .bind(name)
        .bind(json)
        .fetch_one(&mut **tx)
        .await
        .map_err(ApiError::internal)?;
        Ok(Saved { id, updated_at })
    }

    /// The id under which this account stores something that had an id of its own in
    /// the browser. Mixing in the account means that whatever the browser proposes
    /// can neither hit nor reveal the page of somebody else.
    fn derived_id(&self, draft: &str, content: &str) -> Result<String, ApiError> {
        let owner = self.owner.as_deref().ok_or(ApiError::NotFound)?;
        let draft = Uuid::try_parse(draft).map_err(|_| ApiError::InvalidPage)?;
        let mut hasher = Sha256::new();
        hasher.update(format!("{owner} {draft} "));
        hasher.update(content);
        let digest = hasher.finalize();
        let bytes = std::array::from_fn(|i| digest[i]);
        Ok(uuid::Builder::from_custom_bytes(bytes)
            .into_uuid()
            .to_string())
    }

    fn encode(&self, doc: &Document) -> Result<String, ApiError> {
        let json = encode(doc)?;
        match &self.quota {
            Some(quota) if json.len() > quota.max_page_bytes => Err(ApiError::PageTooLarge {
                limit_kb: (quota.max_page_bytes / 1024) as u32,
            }),
            _ => Ok(json),
        }
    }
}

/// Refuses growth once the database is as large as the server allows.
///
/// Counts the space in use and not the size of the file, which does not shrink
/// when something is deleted: SQLite reuses that space. Images have a limit of their
/// own, so that filling it does not stop anybody from saving a page.
async fn check_space(tx: &mut Tx, quota: &Quota) -> Result<(), ApiError> {
    let used: i64 = sqlx::query_scalar(
        "SELECT (page_count - freelist_count) * page_size
                - (SELECT coalesce(sum(space), 0) FROM images)
         FROM pragma_page_count, pragma_freelist_count, pragma_page_size",
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(ApiError::internal)?;
    if used >= quota.max_db_bytes {
        return Err(ApiError::StorageFull);
    }
    Ok(())
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

/// Serializes a document for storage.
///
/// JSON has no infinity: `serde_json` writes it as `null`, which then fails to
/// load as a number. A theme value too large for `f32` arrives as infinity, so
/// without this check it would be stored as a page that never opens again.
fn encode(doc: &Document) -> Result<String, ApiError> {
    let t = &doc.theme;
    let numbers = [
        t.primary.l,
        t.primary.c,
        t.primary.h,
        t.neutral_hue,
        t.radius_rem,
    ];
    if !numbers.iter().all(|n| n.is_finite()) {
        return Err(ApiError::InvalidPage);
    }
    serde_json::to_string(doc).map_err(ApiError::internal)
}
