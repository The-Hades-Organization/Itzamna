//! Cache headers of the files under `/pkg`.

use axum::body::Body;
use axum::extract::Request;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;

/// Lets the browser keep `/pkg` files but makes it check them on every visit.
///
/// The file names carry no hash, so a longer cache could pair new HTML with an
/// old wasm after a deploy, which breaks hydration. The check uses an `ETag`
/// and not the modification date, because rolling back to an older build
/// would look like "not modified since" to a browser that saw the newer one.
pub async fn revalidate(mut request: Request, next: Next) -> Response {
    request.headers_mut().remove(header::IF_MODIFIED_SINCE);
    let known = request.headers_mut().remove(header::IF_NONE_MATCH);

    let mut response = next.run(request).await;
    if response.status() != StatusCode::OK {
        return response;
    }
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    let Some(etag) = etag(response.headers()) else {
        return response;
    };

    if known.is_some_and(|known| matches_etag(&known, &etag)) {
        // Replacing the body before it is polled skips reading the file.
        *response.status_mut() = StatusCode::NOT_MODIFIED;
        *response.body_mut() = Body::empty();
        for name in [
            header::CONTENT_LENGTH,
            header::CONTENT_TYPE,
            header::CONTENT_ENCODING,
        ] {
            response.headers_mut().remove(name);
        }
    }
    response.headers_mut().insert(header::ETAG, etag);
    response
}

/// An `ETag` made of the modification date and size of the file being served.
fn etag(headers: &HeaderMap) -> Option<HeaderValue> {
    let modified = headers.get(header::LAST_MODIFIED)?.to_str().ok()?;
    let length = headers.get(header::CONTENT_LENGTH)?.to_str().ok()?;
    HeaderValue::from_str(&format!("W/\"{modified}-{length}\"")).ok()
}

/// Whether an `If-None-Match` header lists `etag`.
fn matches_etag(if_none_match: &HeaderValue, etag: &HeaderValue) -> bool {
    // The date inside the tag has a comma, so the list cannot be split on it.
    // The quotes are part of the tag, which is what makes a substring safe.
    match (if_none_match.to_str(), etag.to_str()) {
        (Ok(list), Ok(etag)) => list.contains(etag),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etag_changes_with_the_file_and_matches_inside_a_list() {
        let headers = |date: &'static str, len: &'static str| {
            HeaderMap::from_iter([
                (header::LAST_MODIFIED, HeaderValue::from_static(date)),
                (header::CONTENT_LENGTH, HeaderValue::from_static(len)),
            ])
        };
        let new = etag(&headers("Thu, 24 Dec 2026 10:00:00 GMT", "10")).unwrap();
        let old = etag(&headers("Wed, 23 Dec 2026 10:00:00 GMT", "10")).unwrap();
        assert!(matches_etag(&new, &new));
        assert!(!matches_etag(&new, &old));

        let list = format!("\"other\", {}", new.to_str().unwrap());
        assert!(matches_etag(&HeaderValue::from_str(&list).unwrap(), &new));
        assert!(etag(&HeaderMap::new()).is_none());
    }
}
