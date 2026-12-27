//! Receiving and serving images.
//!
//! An image is only for the pages of the editor. With accounts just its owner gets it,
//! and in any mode a browser gets it only for a page of this site. Otherwise the server
//! would be a free place to host files for the rest of the internet.

use std::collections::HashMap;
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{Path, Query};
use axum::http::{HeaderMap, header};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use futures_util::stream;
use tokio::sync::OwnedSemaphorePermit;

use super::Access;
use super::limiter::Slots;
use crate::api::ApiError;

/// Images each client may be receiving. The others of the page wait their turn.
static SENDING: Slots = Slots::new(16);

/// Part of an image. It has the slot, because the server lets go of the body when the end
/// of it is still waiting to leave.
struct Piece {
    bytes: Vec<u8>,
    _slot: Arc<OwnedSemaphorePermit>,
}

impl AsRef<[u8]> for Piece {
    fn as_ref(&self) -> &[u8] {
        &self.bytes
    }
}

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
    let slot = SENDING
        .take(access.client())
        .await
        .ok_or(ApiError::RateLimited {
            retry_after_secs: Slots::WAIT.as_secs() as u32,
        })?;
    let slot = Arc::new(slot);
    let image = images.find(&file).await?.ok_or(ApiError::NotFound)?;
    let length = image.length;
    let headers = [
        (header::CONTENT_TYPE, image.kind.content_type().to_string()),
        (header::CONTENT_LENGTH, length.to_string()),
        // An address never gets another image. `private` and `vary` keep it away from
        // proxies and from the next account in the same browser.
        (
            header::CACHE_CONTROL,
            "private, max-age=86400, immutable".into(),
        ),
        (
            header::VARY,
            "cookie, sec-fetch-site, sec-fetch-dest".into(),
        ),
    ];
    // Read as it is sent. Whole images would let a few connections that never read
    // fill the memory.
    let pieces = stream::try_unfold(0, move |sent| {
        let slot = slot.clone();
        let (images, image) = (images.clone(), image.clone());
        async move {
            if sent >= length {
                return Ok(None);
            }
            match images.piece(&image, sent).await {
                Ok(bytes) if !bytes.is_empty() => {
                    let sent = sent + bytes.len();
                    let piece = Piece { bytes, _slot: slot };
                    Ok(Some((Bytes::from_owner(piece), sent)))
                }
                Ok(_) => Err(std::io::Error::other("the image was deleted meanwhile")),
                Err(e) => Err(std::io::Error::other(e)),
            }
        }
    });
    Ok((headers, Body::from_stream(pieces)).into_response())
}

/// Refuses links to an image and other sites that show it. Browsers send these headers
/// over HTTPS and to their own machine, and no script can change them. Over plain HTTP
/// in a network they do not, and then only `cross-origin-resource-policy` is left.
fn is_for_a_page_of_this_site(headers: &HeaderMap) -> bool {
    let is = |name, allowed: &[&str]| {
        headers
            .get(name)
            .is_none_or(|value| allowed.iter().any(|a| value == a))
    };
    is("sec-fetch-site", &["same-origin"]) && is("sec-fetch-dest", &["image", "empty"])
}
