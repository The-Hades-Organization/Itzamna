//! Who is using the editor, and what they can do with their account.

use leptos::prelude::*;
use pb_i18n::Messages;
use serde::{Deserialize, Serialize};

use super::ApiError;

/// Leads to GitHub and back. An ordinary link, not a route of the interface.
pub const SIGN_IN_PATH: &str = "/auth/github/login";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Viewer {
    /// The server has no accounts: everybody works on the same pages.
    Everybody,
    /// Nobody signed in. The page being edited stays in the browser.
    Guest,
    Account(Account),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// Tells accounts apart in the storage of a browser that several people use.
    pub id: String,
    /// Name on GitHub, only for showing.
    pub login: String,
}

/// Why a sign-in did not work. The server says it in the address it sends the
/// browser back to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignInProblem {
    Cancelled,
    Expired,
    Unavailable,
}

impl SignInProblem {
    const ALL: [Self; 3] = [Self::Cancelled, Self::Expired, Self::Unavailable];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::Unavailable => "unavailable",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.slug() == slug)
    }

    pub fn text(self, m: &Messages) -> &'static str {
        match self {
            Self::Cancelled => m.sign_in_cancelled,
            Self::Expired => m.sign_in_expired,
            Self::Unavailable => m.sign_in_unavailable,
        }
    }
}

/// Ends the session of this browser, or every session of the account.
#[server(name = SignOut, prefix = "/api")]
pub async fn sign_out(everywhere: bool) -> Result<(), ApiError> {
    use super::request::{access, fail};
    let cookie = access()?.sign_out(everywhere).await.map_err(fail)?;
    drop_cookie(cookie);
    Ok(())
}

/// Deletes the account and all its pages. `confirmation` has to be the login, so
/// that a stray request or click is not enough.
#[server(name = DeleteAccount, prefix = "/api")]
pub async fn delete_account(confirmation: String) -> Result<(), ApiError> {
    use super::request::{access, fail};
    let deleted = access()?.delete_account(&confirmation).await;
    drop_cookie(deleted.map_err(fail)?);
    Ok(())
}

#[cfg(feature = "ssr")]
fn drop_cookie(cookie: Option<axum::http::HeaderValue>) {
    if let Some(cookie) = cookie {
        expect_context::<leptos_axum::ResponseOptions>()
            .append_header(axum::http::header::SET_COOKIE, cookie);
    }
}
