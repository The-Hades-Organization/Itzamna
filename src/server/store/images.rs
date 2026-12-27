//! The images one owner sent.
//!
//! They live in the database with the pages, so that a backup is still one file and
//! deleting an account still takes everything with it.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use futures_util::TryStreamExt;
use pb_model::Document;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use uuid::Uuid;

use super::pages::{Tx, new_id};
use super::{Pages, Store};
use crate::api::ApiError;
use crate::server::config::ImageLimits;
use crate::server::image_type::{ImageType, MAX_MEGAPIXELS, Refused};

/// Where images are served. The exported project has them under the same path, so the
/// address inside a page works in both places.
const PATH: &str = "/images/";

/// How long an image that no page uses is kept. Undoing, or edits that a browser could
/// not save yet, can bring it back.
const GRACE: &str = "-7 days";

/// The same when there is no room for a new image.
const GRACE_WHEN_FULL: &str = "-1 day";

/// Looking for room reads every page of the owner while nobody else can save, so a full
/// owner cannot ask for it again before this.
const BETWEEN_SWEEPS: Duration = Duration::from_secs(10 * 60);

/// How much of an image is read at a time.
const PIECE: usize = 128 * 1024;

pub(super) const IMAGES: [&str; 3] = [
    // `space` is what the row takes in the file, and `unused_since` is when it was
    // first seen that no page has it.
    "CREATE TABLE IF NOT EXISTS images (
        id           TEXT PRIMARY KEY,
        owner_id     TEXT REFERENCES users(id) ON DELETE CASCADE,
        kind         TEXT NOT NULL,
        space        INTEGER NOT NULL,
        digest       BLOB NOT NULL,
        created_at   TEXT NOT NULL DEFAULT (datetime('now')),
        unused_since TEXT,
        bytes        BLOB NOT NULL
    )",
    "CREATE INDEX IF NOT EXISTS idx_images_owner_space ON images(owner_id, space)",
    "CREATE INDEX IF NOT EXISTS idx_images_owner_digest ON images(owner_id, digest)",
];

/// The images of the owner of some [`Pages`]. As there, the owner is part of every
/// query, and the image of somebody else is one that does not exist.
#[derive(Clone)]
pub struct Images {
    pool: SqlitePool,
    owner: Option<String>,
    sweeps: Sweeps,
}

/// When each owner last had the images looked through for want of room.
#[derive(Clone, Default)]
pub(super) struct Sweeps(Arc<Mutex<HashMap<Option<String>, Instant>>>);

impl Sweeps {
    fn may_start(&self, owner: &Option<String>) -> bool {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        last.retain(|_, at| at.elapsed() < BETWEEN_SWEEPS);
        if last.contains_key(owner) {
            return false;
        }
        last.insert(owner.clone(), Instant::now());
        true
    }

    #[cfg(test)]
    pub(super) fn forget(&self) {
        self.0.lock().unwrap().clear();
    }
}

/// An image that can be read.
#[derive(Clone)]
pub struct FoundImage {
    id: String,
    pub kind: ImageType,
    pub length: usize,
}

/// An image without its bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredImage {
    id: String,
    kind: String,
    /// What it takes in the database, a little more than its bytes.
    pub space: i64,
}

impl StoredImage {
    /// The address inside a page.
    pub fn path(&self) -> String {
        format!("{PATH}{}.{}", self.id, self.kind)
    }
}

impl Pages {
    pub fn images(&self) -> Images {
        Images {
            pool: self.pool.clone(),
            owner: self.owner.clone(),
            sweeps: self.sweeps.clone(),
        }
    }
}

impl Images {
    /// Stores an image and returns its address. Sending the same one again gives the
    /// address it already has.
    pub async fn add(&self, bytes: &[u8], limits: &ImageLimits) -> Result<String, ApiError> {
        if bytes.len() > limits.max_image_bytes() {
            return Err(ApiError::ImageTooLarge {
                limit_kb: limits.max_image_kb,
            });
        }
        let kind = ImageType::of(bytes).map_err(|refused| match refused {
            Refused::Unknown => ApiError::NotAnImage,
            Refused::TooManyPixels => ApiError::TooManyPixels {
                limit_mp: MAX_MEGAPIXELS,
            },
        })?;
        let digest = Sha256::digest(bytes).to_vec();
        let space = space_of(bytes.len());

        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(ApiError::internal)?;
        let known: Option<String> = sqlx::query_scalar(
            "UPDATE images SET unused_since = NULL WHERE owner_id IS ? AND digest = ?
             RETURNING id",
        )
        .bind(&self.owner)
        .bind(&digest)
        .fetch_optional(&mut *tx)
        .await
        .map_err(ApiError::internal)?;
        if let Some(id) = known {
            tx.commit().await.map_err(ApiError::internal)?;
            return Ok(address(id, kind));
        }

        let mut fits = self.check_room(&mut tx, space, limits).await;
        if matches!(&fits, Err(error) if *error != ApiError::Internal)
            && self.sweeps.may_start(&self.owner)
        {
            sweep(&mut tx, self.owner.as_deref(), GRACE_WHEN_FULL)
                .await
                .map_err(ApiError::internal)?;
            fits = self.check_room(&mut tx, space, limits).await;
        }
        if fits.is_ok() {
            let id = new_id();
            sqlx::query(
                "INSERT INTO images (id, owner_id, kind, space, digest, bytes)
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&self.owner)
            .bind(kind.extension())
            .bind(space)
            .bind(digest)
            .bind(bytes)
            .execute(&mut *tx)
            .await
            .map_err(ApiError::internal)?;
            tx.commit().await.map_err(ApiError::internal)?;
            return Ok(address(id, kind));
        }
        // What the sweep found is worth keeping even without room for this one.
        tx.commit().await.map_err(ApiError::internal)?;
        Err(fits.err().unwrap_or(ApiError::Internal))
    }

    async fn check_room(
        &self,
        tx: &mut Tx,
        space: i64,
        limits: &ImageLimits,
    ) -> Result<(), ApiError> {
        // Shared images are one set, so the limit of the server is the only one.
        if self.owner.is_some() {
            let (count, used): (i64, i64) = sqlx::query_as(
                "SELECT count(*), coalesce(sum(space), 0) FROM images WHERE owner_id IS ?",
            )
            .bind(&self.owner)
            .fetch_one(&mut **tx)
            .await
            .map_err(ApiError::internal)?;
            if count >= i64::from(limits.max_images) {
                return Err(ApiError::TooManyImages {
                    limit: limits.max_images,
                });
            }
            if used + space > megabytes(limits.max_images_mb) {
                return Err(ApiError::ImageSpaceFull {
                    limit_mb: limits.max_images_mb,
                });
            }
        }
        let used: i64 = sqlx::query_scalar("SELECT coalesce(sum(space), 0) FROM images")
            .fetch_one(&mut **tx)
            .await
            .map_err(ApiError::internal)?;
        if used + space > megabytes(limits.max_all_images_mb) {
            return Err(ApiError::NoRoomForImages);
        }
        Ok(())
    }

    /// The image behind a file name such as `<id>.png`.
    pub async fn find(&self, file: &str) -> Result<Option<FoundImage>, ApiError> {
        let Some((id, extension)) = file.split_once('.') else {
            return Ok(None);
        };
        let Some(kind) = ImageType::from_extension(extension) else {
            return Ok(None);
        };
        let length: Option<i64> = sqlx::query_scalar(
            "SELECT length(bytes) FROM images WHERE owner_id IS ? AND id = ? AND kind = ?",
        )
        .bind(&self.owner)
        .bind(id)
        .bind(extension)
        .fetch_optional(&self.pool)
        .await
        .map_err(ApiError::internal)?;
        Ok(length.map(|length| FoundImage {
            id: id.into(),
            kind,
            length: length as usize,
        }))
    }

    /// Up to [`PIECE`] bytes of `image` after the first `from`. Nothing if it was deleted
    /// meanwhile.
    pub async fn piece(&self, image: &FoundImage, from: usize) -> Result<Vec<u8>, sqlx::Error> {
        sqlx::query_scalar("SELECT substr(bytes, ?, ?) FROM images WHERE owner_id IS ? AND id = ?")
            .bind(from as i64 + 1)
            .bind(PIECE as i64)
            .bind(&self.owner)
            .bind(&image.id)
            .fetch_optional(&self.pool)
            .await
            .map(Option::unwrap_or_default)
    }

    /// The bytes of `image`, unless it was deleted meanwhile.
    pub async fn bytes(&self, image: &StoredImage) -> Result<Option<Vec<u8>>, sqlx::Error> {
        sqlx::query_scalar("SELECT bytes FROM images WHERE owner_id IS ? AND id = ?")
            .bind(&self.owner)
            .bind(&image.id)
            .fetch_optional(&self.pool)
            .await
    }

    /// The images of this owner that `doc` uses.
    pub async fn used_by(&self, doc: &Document) -> Result<Vec<StoredImage>, ApiError> {
        let json = serde_json::to_string(doc).map_err(ApiError::internal)?;
        let used: HashSet<&str> = ids_in(&json).collect();
        if used.is_empty() {
            return Ok(Vec::new());
        }
        let rows: Vec<(String, String, i64)> =
            sqlx::query_as("SELECT id, kind, space FROM images WHERE owner_id IS ? ORDER BY id")
                .bind(&self.owner)
                .fetch_all(&self.pool)
                .await
                .map_err(ApiError::internal)?;
        Ok(rows
            .into_iter()
            .filter(|(id, ..)| used.contains(id.as_str()))
            .map(|(id, kind, space)| StoredImage { id, kind, space })
            .collect())
    }
}

impl Store {
    /// Deletes the images that no page has used for a while. Returns how many.
    pub async fn remove_unused_images(&self) -> Result<u64, sqlx::Error> {
        let owners: Vec<Option<String>> =
            sqlx::query_scalar("SELECT DISTINCT owner_id FROM images")
                .fetch_all(&self.pool)
                .await?;
        let mut removed = 0;
        for owner in owners {
            // One transaction for each, so that nobody waits for all of them to save.
            let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
            removed += sweep(&mut tx, owner.as_deref(), GRACE).await?;
            tx.commit().await?;
        }
        Ok(removed)
    }
}

/// Notes which images of `owner` are in use, and deletes those that have not been for
/// longer than `grace`.
///
/// It looks for addresses in the text of the pages and not in their fields, so it does
/// not depend on being able to read every one of them.
async fn sweep(tx: &mut Tx, owner: Option<&str>, grace: &str) -> Result<u64, sqlx::Error> {
    let images: Vec<(String, bool)> =
        sqlx::query_as("SELECT id, unused_since IS NOT NULL FROM images WHERE owner_id IS ?")
            .bind(owner)
            .fetch_all(&mut **tx)
            .await?;
    if images.is_empty() {
        return Ok(0);
    }
    // Only ids of images are kept: a page can name any number of others.
    let known: HashSet<&str> = images.iter().map(|(id, _)| id.as_str()).collect();
    let mut used = HashSet::new();
    {
        let mut pages =
            sqlx::query_scalar::<_, String>("SELECT doc_json FROM documents WHERE owner_id IS ?")
                .bind(owner)
                .fetch(&mut **tx);
        while let Some(json) = pages.try_next().await? {
            used.extend(ids_in(&json).filter_map(|id| known.get(id).copied()));
        }
    }
    for (id, marked) in &images {
        let sql = match (used.contains(id.as_str()), *marked) {
            (true, true) => "UPDATE images SET unused_since = NULL WHERE id = ?",
            (false, false) => "UPDATE images SET unused_since = datetime('now') WHERE id = ?",
            _ => continue,
        };
        sqlx::query(sql).bind(id).execute(&mut **tx).await?;
    }
    sqlx::query("DELETE FROM images WHERE owner_id IS ? AND unused_since <= datetime('now', ?)")
        .bind(owner)
        .bind(grace)
        .execute(&mut **tx)
        .await
        .map(|result| result.rows_affected())
}

/// The ids in the addresses of images inside the text of a page.
fn ids_in(json: &str) -> impl Iterator<Item = &str> {
    json.split(PATH)
        .skip(1)
        .filter_map(|rest| rest.get(..36))
        .filter(|id| Uuid::try_parse(id).is_ok())
}

fn address(id: String, kind: ImageType) -> String {
    format!("{PATH}{id}.{}", kind.extension())
}

/// What an image takes in the file: whole pages of 4 KB, and one more for the row.
/// Counting only the bytes would let a great many tiny images take far more.
fn space_of(length: usize) -> i64 {
    const PAGE: usize = 4096;
    ((length.div_ceil(PAGE) + 1) * PAGE) as i64
}

fn megabytes(mb: u32) -> i64 {
    i64::from(mb) * 1024 * 1024
}
