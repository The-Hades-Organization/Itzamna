//! Database access. Only exists in the server build.

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use std::str::FromStr;
use std::sync::OnceLock;
use std::time::Duration;

static POOL: OnceLock<SqlitePool> = OnceLock::new();

/// Opens the database and makes sure the schema exists.
///
/// The file and its directory are created when missing, so the first run needs
/// no manual setup.
pub async fn init(url: &str) -> Result<(), sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        // With WAL a save does not block whoever is opening a page, and
        // `NORMAL` drops one fsync per save. A power cut may lose the last
        // saves but cannot corrupt the file.
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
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

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS documents (
            id         TEXT PRIMARY KEY,
            name       TEXT NOT NULL,
            doc_json   TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
    )
    .execute(&pool)
    .await?;

    // The document list is always sorted by most recent update.
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_documents_updated ON documents(updated_at DESC)")
        .execute(&pool)
        .await?;

    let _ = POOL.set(pool);
    Ok(())
}

/// Closes the connections, which also folds the WAL back into the database file.
pub async fn close() {
    if let Some(pool) = POOL.get() {
        pool.close().await;
    }
}

pub fn pool() -> &'static SqlitePool {
    POOL.get()
        .expect("database not initialized: call db::init at startup")
}
