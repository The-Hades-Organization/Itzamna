//! What a request to the server can fail with.
//!
//! The variants cross the network and are translated in the browser, so the
//! server never sends text for people to read. The cause of an internal failure
//! stays in the server log.

use leptos::server_fn::codec::JsonEncoding;
use leptos::server_fn::error::{FromServerFnError, ServerFnErrorErr};
use pb_i18n::Messages;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApiError {
    /// The page does not exist, or belongs to somebody else: the answer is the same.
    NotFound,
    /// Nobody is signed in, or the session ended.
    SignedOut,
    /// The name typed to confirm deleting an account is not the one it has.
    WrongConfirmation,
    /// The page has values that cannot be stored.
    InvalidPage,
    /// A newer version of Itzamna saved the page.
    NewerFormat,
    TooManyPages {
        limit: u32,
    },
    PageTooLarge {
        limit_kb: u32,
    },
    /// The database reached the size the server allows.
    StorageFull,
    RateLimited {
        retry_after_secs: u32,
    },
    /// The request came from another site.
    CrossSite,
    Internal,
    /// The browser refused to keep a draft. Only happens there.
    BrowserStorage,
    /// No answer, or one that is not from this server. Holds the technical cause.
    Protocol(String),
}

impl ApiError {
    /// The error in the language of `m`.
    pub fn text(&self, m: &Messages) -> String {
        match self {
            Self::NotFound => m.error_not_found.into(),
            Self::SignedOut => m.error_signed_out.into(),
            Self::WrongConfirmation => m.error_wrong_confirmation.into(),
            Self::InvalidPage => m.error_invalid_page.into(),
            Self::NewerFormat => m.error_newer_format.into(),
            Self::TooManyPages { limit } => (m.error_too_many_pages)(*limit),
            Self::PageTooLarge { limit_kb } => (m.error_page_too_large)(*limit_kb),
            Self::StorageFull => m.error_storage_full.into(),
            Self::RateLimited { retry_after_secs } => (m.error_rate_limited)(*retry_after_secs),
            Self::CrossSite | Self::Internal => m.error_internal.into(),
            Self::BrowserStorage => m.error_browser_storage.into(),
            Self::Protocol(_) => m.error_unreachable.into(),
        }
    }
}

impl FromServerFnError for ApiError {
    type Encoder = JsonEncoding;

    fn from_server_fn_error(value: ServerFnErrorErr) -> Self {
        let cause = value.to_string();
        // A page inside a request or an answer: one side is older than the other.
        if pb_model::is_newer_format(&cause) {
            return Self::NewerFormat;
        }
        Self::Protocol(cause)
    }
}

#[cfg(feature = "ssr")]
mod http {
    use super::ApiError;
    use axum::Json;
    use axum::http::{HeaderValue, StatusCode, header};
    use axum::response::{IntoResponse, Response};

    impl ApiError {
        pub fn status(&self) -> StatusCode {
            match self {
                Self::NotFound => StatusCode::NOT_FOUND,
                Self::SignedOut => StatusCode::UNAUTHORIZED,
                Self::NewerFormat => StatusCode::CONFLICT,
                Self::CrossSite | Self::TooManyPages { .. } => StatusCode::FORBIDDEN,
                Self::InvalidPage | Self::WrongConfirmation => StatusCode::UNPROCESSABLE_ENTITY,
                Self::PageTooLarge { .. } => StatusCode::PAYLOAD_TOO_LARGE,
                Self::StorageFull => StatusCode::INSUFFICIENT_STORAGE,
                Self::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
                Self::BrowserStorage | Self::Protocol(_) => StatusCode::BAD_REQUEST,
                Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
            }
        }

        /// Why a page could not be read. Only the newer format is worth telling apart.
        pub fn unreadable(cause: pb_model::ReadError) -> Self {
            match cause {
                pb_model::ReadError::Newer { .. } => Self::NewerFormat,
                pb_model::ReadError::Invalid(_) => Self::internal(cause),
            }
        }

        /// Logs the cause and returns a generic error: database messages carry
        /// file paths and SQL that the client has no use for.
        pub fn internal(cause: impl std::fmt::Display) -> Self {
            leptos::logging::error!("internal error: {cause}");
            Self::Internal
        }
    }

    /// The same bytes a server function answers with, for the routes and
    /// middlewares that are not one.
    impl IntoResponse for ApiError {
        fn into_response(self) -> Response {
            let retry = match self {
                Self::RateLimited { retry_after_secs } => Some(retry_after_secs),
                _ => None,
            };
            let mut response = (self.status(), Json(self)).into_response();
            if let Some(seconds) = retry {
                response
                    .headers_mut()
                    .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
            }
            response
        }
    }
}
