//! People, how they prove who they are, and their sessions.

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::api::ApiError;
use crate::server::token::Token;

/// How long a session lasts without being used.
pub const SESSION_DAYS: u32 = 60;

/// Who a provider says somebody is.
#[derive(Debug, Clone, PartialEq)]
pub struct Identity {
    pub provider: &'static str,
    /// Stable within the provider and never given to somebody else.
    pub subject: String,
    /// Only for showing.
    pub login: String,
}

/// Somebody with a valid session. Nothing outside this file can make one, which is
/// what makes it safe to give pages to whoever holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct User {
    id: String,
    login: String,
}

impl User {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn login(&self) -> &str {
        &self.login
    }
}

#[derive(Clone)]
pub struct Accounts {
    pool: SqlitePool,
}

impl Accounts {
    pub(super) fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// Starts a session for `identity`, creating the account the first time.
    ///
    /// The token is always new, and the `previous` one of this browser stops
    /// working.
    pub async fn sign_in(
        &self,
        identity: &Identity,
        previous: Option<&Token>,
    ) -> Result<Token, ApiError> {
        let token = Token::random().map_err(ApiError::internal)?;
        self.start_session(identity, previous, &token)
            .await
            .map_err(ApiError::internal)?;
        Ok(token)
    }

    async fn start_session(
        &self,
        identity: &Identity,
        previous: Option<&Token>,
        token: &Token,
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let known: Option<String> = sqlx::query_scalar(
            "UPDATE identities SET login = ? WHERE provider = ? AND subject = ?
             RETURNING user_id",
        )
        .bind(&identity.login)
        .bind(identity.provider)
        .bind(&identity.subject)
        .fetch_optional(&mut *tx)
        .await?;

        let user = match known {
            Some(user) => user,
            None => {
                let user = Uuid::new_v4().to_string();
                sqlx::query("INSERT INTO users (id) VALUES (?)")
                    .bind(&user)
                    .execute(&mut *tx)
                    .await?;
                sqlx::query(
                    "INSERT INTO identities (provider, subject, user_id, login)
                     VALUES (?, ?, ?, ?)",
                )
                .bind(identity.provider)
                .bind(&identity.subject)
                .bind(&user)
                .bind(&identity.login)
                .execute(&mut *tx)
                .await?;
                user
            }
        };

        if let Some(previous) = previous {
            sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
                .bind(previous.hash())
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query(
            "INSERT INTO sessions (token_hash, user_id, expires_at)
             VALUES (?, ?, datetime('now', ?))",
        )
        .bind(token.hash())
        .bind(&user)
        .bind(format!("+{SESSION_DAYS} days"))
        .execute(&mut *tx)
        .await?;
        tx.commit().await
    }

    /// Whose session this is, if it is still valid, and whether it was extended.
    ///
    /// Using a session extends it, at most once a day so that reading pages does
    /// not turn into writing to the database.
    pub async fn authenticate(&self, token: &Token) -> Result<Option<(User, bool)>, ApiError> {
        let hash = token.hash();
        let row: Option<(String, String, bool)> = sqlx::query_as(
            "SELECT s.user_id, i.login, s.last_used_at < datetime('now', '-1 day')
             FROM sessions s JOIN identities i ON i.user_id = s.user_id
             WHERE s.token_hash = ? AND s.expires_at > datetime('now') LIMIT 1",
        )
        .bind(&hash)
        .fetch_optional(&self.pool)
        .await
        .map_err(ApiError::internal)?;
        let Some((id, login, stale)) = row else {
            return Ok(None);
        };
        if stale {
            sqlx::query(
                "UPDATE sessions SET last_used_at = datetime('now'),
                 expires_at = datetime('now', ?) WHERE token_hash = ?",
            )
            .bind(format!("+{SESSION_DAYS} days"))
            .bind(&hash)
            .execute(&self.pool)
            .await
            .map_err(ApiError::internal)?;
        }
        Ok(Some((User { id, login }, stale)))
    }

    pub async fn sign_out(&self, token: &Token) -> Result<(), ApiError> {
        self.delete("DELETE FROM sessions WHERE token_hash = ?", &token.hash())
            .await
    }

    /// Ends every session of the account, this one included.
    pub async fn sign_out_everywhere(&self, user: &User) -> Result<(), ApiError> {
        self.delete("DELETE FROM sessions WHERE user_id = ?", &user.id)
            .await
    }

    /// Deletes the account with its identities, sessions and pages.
    pub async fn delete_account(&self, user: &User) -> Result<(), ApiError> {
        self.delete("DELETE FROM users WHERE id = ?", &user.id)
            .await
    }

    async fn delete(&self, sql: &'static str, key: &str) -> Result<(), ApiError> {
        sqlx::query(sql)
            .bind(key)
            .execute(&self.pool)
            .await
            .map(drop)
            .map_err(ApiError::internal)
    }

    /// Forgets sessions that no longer work. Never touches pages.
    pub async fn remove_expired_sessions(&self) -> Result<u64, sqlx::Error> {
        sqlx::query("DELETE FROM sessions WHERE expires_at <= datetime('now')")
            .execute(&self.pool)
            .await
            .map(|result| result.rows_affected())
    }
}
