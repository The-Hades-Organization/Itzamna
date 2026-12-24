//! Consistent copies of the database while it is in use.

use std::path::{Path, PathBuf};
use std::time::Duration;

use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection};

use super::Store;
use crate::server::config::BackupConfig;

const PREFIX: &str = "itzamna-";
const SUFFIX: &str = ".db";

/// Fixed on purpose: the last attempt that failed is overwritten by the next.
const UNFINISHED: &str = "unfinished.tmp";

type Error = Box<dyn std::error::Error + Send + Sync>;

impl Store {
    /// Makes a backup unless the newest is recent enough, then deletes the ones
    /// beyond the limit. Returns the file created.
    pub async fn back_up_if_due(&self, config: &BackupConfig) -> Result<Option<PathBuf>, Error> {
        create_dir(&config.dir)?;
        if let Some(newest) = list(&config.dir)?.last() {
            // An age that cannot be told, or in the future, counts as old.
            let age = newest.metadata()?.modified()?.elapsed();
            if age.is_ok_and(|age| age < config.every) {
                return Ok(None);
            }
        }
        let file = self.back_up(&config.dir).await?;
        let backups = list(&config.dir)?;
        for old in backups.iter().rev().skip(config.keep as usize) {
            std::fs::remove_file(old)?;
        }
        Ok(Some(file))
    }

    /// Copies the database into `dir`, checks the copy and gives it its name.
    async fn back_up(&self, dir: &Path) -> Result<PathBuf, Error> {
        let temporary = dir.join(UNFINISHED);
        create_private(&temporary)?;
        // `VACUUM INTO` accepts an existing file when it is empty.
        sqlx::query("VACUUM INTO ?")
            .bind(temporary.to_str().ok_or("BACKUP_DIR is not valid UTF-8")?)
            .execute(&self.pool)
            .await?;

        let mut copy = SqliteConnectOptions::new()
            .filename(&temporary)
            .busy_timeout(Duration::from_secs(5))
            .connect()
            .await?;
        // A session revoked after the backup must not work again when it is
        // restored. People sign in again and find their pages.
        sqlx::query("DELETE FROM sessions")
            .execute(&mut copy)
            .await?;
        let check: String = sqlx::query_scalar("PRAGMA quick_check")
            .fetch_one(&mut copy)
            .await?;
        let name: String = sqlx::query_scalar("SELECT strftime('%Y%m%dT%H%M%fZ', 'now')")
            .fetch_one(&mut copy)
            .await?;
        copy.close().await?;
        if check != "ok" {
            return Err(format!("the copy is damaged: {check}").into());
        }

        let file = dir.join(format!("{PREFIX}{name}{SUFFIX}"));
        std::fs::File::open(&temporary)?.sync_all()?;
        std::fs::rename(&temporary, &file)?;
        Ok(file)
    }
}

/// The finished backups in `dir`, oldest first. The date in the name sorts.
fn list(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with(PREFIX) && name.ends_with(SUFFIX) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn create_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// Creates an empty file that only the user running the server can read.
fn create_private(file: &Path) -> std::io::Result<()> {
    let _ = std::fs::remove_file(file);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(file).map(drop)
}
