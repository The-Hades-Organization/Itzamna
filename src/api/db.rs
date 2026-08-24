//! Acesso ao banco. So' existe no build de servidor.

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::str::FromStr;
use std::sync::OnceLock;

static POOL: OnceLock<SqlitePool> = OnceLock::new();

/// Abre o banco e garante o schema.
///
/// `create_if_missing` deixa o primeiro `cargo leptos watch` funcionar sem
/// nenhum passo manual de setup.
pub async fn init(url: &str) -> Result<(), sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
    let pool = SqlitePoolOptions::new().max_connections(4).connect_with(options).await?;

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

    // A lista de documentos e' sempre ordenada por atualizacao mais recente.
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_documents_updated ON documents(updated_at DESC)")
        .execute(&pool)
        .await?;

    let _ = POOL.set(pool);
    Ok(())
}

pub fn pool() -> &'static SqlitePool {
    POOL.get().expect("banco nao inicializado: chame db::init no arranque")
}
