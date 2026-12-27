//! The SQLite database.
//!
//! The pool is private to this module, so code elsewhere only reaches the data
//! through [`Pages`], which carries the owner and puts it in every query, and
//! [`Accounts`], which decides who somebody is. There is no way to ask for a page
//! without saying whose it is.

mod accounts;
mod backup;
mod images;
mod pages;

use std::str::FromStr;
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};

pub use accounts::{Accounts, Identity, SESSION_DAYS, User};
pub use images::{Images, StoredImage};
pub use pages::Pages;
pub(super) use pages::{Quota, new_id};

/// Pages without an owner are shared. They include every page created before
/// accounts existed.
const DOCUMENTS: &str = "CREATE TABLE IF NOT EXISTS documents (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    doc_json   TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    owner_id   TEXT REFERENCES users(id) ON DELETE CASCADE
)";

/// A user is only an id. How they prove who they are is in `identities`, so that
/// an account can have more than one way in. `subject` is the id the provider
/// never reassigns.
const ACCOUNTS: [&str; 5] = [
    "CREATE TABLE IF NOT EXISTS users (
        id         TEXT PRIMARY KEY,
        created_at TEXT NOT NULL DEFAULT (datetime('now'))
    )",
    "CREATE TABLE IF NOT EXISTS identities (
        provider   TEXT NOT NULL,
        subject    TEXT NOT NULL,
        user_id    TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        login      TEXT NOT NULL,
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        PRIMARY KEY (provider, subject)
    )",
    "CREATE INDEX IF NOT EXISTS idx_identities_user ON identities(user_id)",
    "CREATE TABLE IF NOT EXISTS sessions (
        token_hash   TEXT PRIMARY KEY,
        user_id      TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        created_at   TEXT NOT NULL DEFAULT (datetime('now')),
        expires_at   TEXT NOT NULL,
        last_used_at TEXT NOT NULL DEFAULT (datetime('now'))
    )",
    "CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id)",
];

/// Version of the tables, kept in `user_version`. The pages inside them have a version
/// of their own, [`pb_model::FORMAT`].
///
/// Raise it, here and in the `PRAGMA` of [`migrate`], only when an older build would
/// damage or misread the result. A new table is no reason to: it would stop people
/// from going back to the previous version for nothing.
const SCHEMA: i64 = 1;

#[derive(Clone)]
pub struct Store {
    pool: SqlitePool,
    sweeps: images::Sweeps,
}

impl Store {
    /// Opens the database and brings the schema up to date.
    ///
    /// The file and its directory are created when missing, so the first run needs
    /// no manual setup.
    pub async fn open(url: &str) -> Result<Self, sqlx::Error> {
        let options = SqliteConnectOptions::from_str(url)?
            .create_if_missing(true)
            // With WAL a save does not block whoever is opening a page, and
            // `NORMAL` drops one fsync per save. A power cut may lose the last
            // saves but cannot corrupt the file.
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));

        if let Some(dir) = options.get_filename().parent() {
            // A failure here shows up right below, as an error opening the file.
            let _ = tokio::fs::create_dir_all(dir).await;
        }

        // SQLite has a single writer and every query here takes well under a
        // millisecond. Each connection costs a thread and its own page cache.
        let pool = SqlitePoolOptions::new()
            .max_connections(2)
            .connect_with(options)
            .await?;

        migrate(&pool).await?;
        Ok(Self {
            pool,
            sweeps: images::Sweeps::default(),
        })
    }

    /// Closes the connections, which also folds the WAL back into the database file.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    /// Rows of every table, for tests that check that nothing was written.
    #[cfg(test)]
    pub(super) async fn count_everything(&self) -> usize {
        let rows: i64 = sqlx::query_scalar(
            "SELECT (SELECT count(*) FROM documents) + (SELECT count(*) FROM users)
             + (SELECT count(*) FROM identities) + (SELECT count(*) FROM sessions)
             + (SELECT count(*) FROM images)",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap();
        rows as usize
    }

    pub fn accounts(&self) -> Accounts {
        Accounts::new(self.pool.clone())
    }

    /// The pages everybody shares.
    pub fn shared_pages(&self) -> Pages {
        Pages::shared(self.pool.clone(), self.sweeps.clone())
    }

    /// The pages of one account. A [`User`] only comes from a valid session.
    pub(super) fn pages_of(&self, user: &User, quota: Quota) -> Pages {
        Pages::owned(self.pool.clone(), self.sweeps.clone(), user, quota)
    }
}

/// Creates the schema, or adds what a database from an older build lacks.
///
/// It is one transaction, so an interruption leaves the database as it was.
/// Builds that know nothing about accounts still open the result, and see every
/// page in it.
async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let found: i64 = sqlx::query_scalar("PRAGMA user_version")
        .fetch_one(&mut *tx)
        .await?;
    if found > SCHEMA {
        let cause = format!(
            "a newer version of Itzamna wrote it (schema {found}, and this version knows \
             up to {SCHEMA}). Update Itzamna, or restore a backup from before the update"
        );
        return Err(sqlx::Error::Configuration(cause.into()));
    }
    for sql in ACCOUNTS {
        sqlx::query(sql).execute(&mut *tx).await?;
    }
    sqlx::query(DOCUMENTS).execute(&mut *tx).await?;
    for sql in images::IMAGES {
        sqlx::query(sql).execute(&mut *tx).await?;
    }
    let has_owner: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('documents') WHERE name = 'owner_id')",
    )
    .fetch_one(&mut *tx)
    .await?;
    if !has_owner {
        sqlx::query(
            "ALTER TABLE documents
             ADD COLUMN owner_id TEXT REFERENCES users(id) ON DELETE CASCADE",
        )
        .execute(&mut *tx)
        .await?;
    }
    // Pages are always listed by owner and most recent update.
    sqlx::query(
        "CREATE INDEX IF NOT EXISTS idx_documents_owner_updated
         ON documents(owner_id, updated_at DESC)",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query("DROP INDEX IF EXISTS idx_documents_updated")
        .execute(&mut *tx)
        .await?;
    sqlx::query("PRAGMA user_version = 1")
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

#[cfg(test)]
mod tests;
