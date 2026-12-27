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
    /// The page has more items than the server can show.
    PageTooComplex,
    /// The database reached the size the server allows.
    StorageFull,
    /// The file is not an image of a type the server takes.
    NotAnImage,
    ImageTooLarge {
        limit_kb: u32,
    },
    TooManyPixels {
        limit_mp: u32,
    },
    /// The account has as many images as it may.
    TooManyImages {
        limit: u32,
    },
    /// The images of the account take all the space they may.
    ImageSpaceFull {
        limit_mb: u32,
    },
    /// The images of everybody take all the space the server gives them.
    NoRoomForImages,
    /// The server takes no images.
    ImagesOff,
    /// The images of the page are too much for one export.
    ExportTooLarge {
        limit_mb: u32,
    },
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
            Self::PageTooComplex => m.error_page_too_complex.into(),
            Self::StorageFull => m.error_storage_full.into(),
            Self::NotAnImage => m.error_not_an_image.into(),
            Self::ImageTooLarge { limit_kb } => (m.error_image_too_large)(*limit_kb),
            Self::TooManyPixels { limit_mp } => (m.error_too_many_pixels)(*limit_mp),
            Self::TooManyImages { limit } => (m.error_too_many_images)(*limit),
            Self::ImageSpaceFull { limit_mb } => (m.error_image_space_full)(*limit_mb),
            Self::NoRoomForImages => m.error_no_room_for_images.into(),
            Self::ImagesOff => m.error_images_off.into(),
            Self::ExportTooLarge { limit_mb } => (m.error_export_too_large)(*limit_mb),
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
                Self::CrossSite
                | Self::TooManyPages { .. }
                | Self::TooManyImages { .. }
                | Self::ImageSpaceFull { .. }
                | Self::ImagesOff => StatusCode::FORBIDDEN,
                Self::InvalidPage | Self::WrongConfirmation | Self::TooManyPixels { .. } => {
                    StatusCode::UNPROCESSABLE_ENTITY
                }
                Self::NotAnImage => StatusCode::UNSUPPORTED_MEDIA_TYPE,
                Self::PageTooLarge { .. }
                | Self::PageTooComplex
                | Self::ImageTooLarge { .. }
                | Self::ExportTooLarge { .. } => StatusCode::PAYLOAD_TOO_LARGE,
                Self::StorageFull | Self::NoRoomForImages => StatusCode::INSUFFICIENT_STORAGE,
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
