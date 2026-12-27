//! Receiving and serving images.
//!
//! An image is only for the pages of the editor. With accounts just its owner gets it,
//! and in any mode a browser gets it only for a page of this site. Otherwise the server
//! would be a free place to host files for the rest of the internet.

use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};

use super::Access;
use crate::api::ApiError;

/// Stores the image in the body and answers with its address. `account` is the one the
/// editor was loaded for, as in the server functions.
pub async fn upload(
    Query(params): Query<HashMap<String, String>>,
    Extension(access): Extension<Access>,
    body: Bytes,
) -> Result<Json<String>, ApiError> {
    let account = params.get("account").map(String::as_str);
    access.add_image(account, &body).await.map(Json)
}

pub async fn show(
    Path(file): Path<String>,
    Extension(access): Extension<Access>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    if !is_for_a_page_of_this_site(&headers) {
        return Err(ApiError::NotFound);
    }
    let images = access.pages().map_err(|_| ApiError::NotFound)?.images();
    let (kind, bytes) = images.find(&file).await?.ok_or(ApiError::NotFound)?;
    Ok((
        [
            (header::CONTENT_TYPE, kind.content_type()),
            // An address never gets another image. `private` and `vary` keep it away
            // from proxies and from the next account in the same browser.
            (header::CACHE_CONTROL, "private, max-age=86400, immutable"),
            (header::VARY, "cookie, sec-fetch-site, sec-fetch-dest"),
        ],
        bytes,
    )
        .into_response())
}

/// Refuses links to an image and other sites that show it. Every current browser sends
/// these headers and no script can change them.
fn is_for_a_page_of_this_site(headers: &HeaderMap) -> bool {
    let is = |name, allowed: &[&str]| {
        headers
            .get(name)
            .is_none_or(|value| allowed.iter().any(|a| value == a))
    };
    is("sec-fetch-site", &["same-origin"]) && is("sec-fetch-dest", &["image", "empty"])
}
