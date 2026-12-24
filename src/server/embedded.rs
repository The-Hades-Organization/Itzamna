//! Serves `target/site` from inside the binary, for hosts that deploy a single file.
//!
//! Embedded files win over the site root on disk, and never reach the `/pkg` route
//! that serves it, so each response gets its cache headers from one place only.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use axum::{
    extract::Request,
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use include_dir::{Dir, include_dir};

static SITE: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/target/site");

/// One tag for the whole build: every asset changes together, with the binary.
static ETAG: LazyLock<HeaderValue> = LazyLock::new(|| {
    fn walk(dir: &Dir<'_>, hasher: &mut DefaultHasher) {
        for file in dir.files() {
            file.path().hash(hasher);
            file.contents().hash(hasher);
        }
        for sub in dir.dirs() {
            walk(sub, hasher);
        }
    }
    let mut hasher = DefaultHasher::new();
    walk(&SITE, &mut hasher);
    HeaderValue::from_str(&format!("W/\"{:016x}\"", hasher.finish()))
        .expect("hex is a valid header")
});

/// Whether an item of `Accept-Encoding`, such as `gzip;q=0.8`, allows `encoding`.
fn accepts(item: &str, encoding: &str) -> bool {
    let (name, weight) = item.split_once(';').unwrap_or((item, ""));
    name.trim() == encoding && !matches!(weight.trim(), "q=0" | "q=0.0" | "q=0.00" | "q=0.000")
}

/// Middleware: answers when the path is an embedded asset, otherwise calls the app.
pub async fn serve(request: Request, next: Next) -> Response {
    let path = request.uri().path().trim_start_matches('/');
    let is_read = matches!(*request.method(), Method::GET | Method::HEAD);
    let Some(file) = SITE.get_file(path).filter(|_| is_read) else {
        return next.run(request).await;
    };

    let mut headers = HeaderMap::new();
    headers.insert(header::ETAG, ETAG.clone());
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    headers.insert(header::VARY, HeaderValue::from_static("accept-encoding"));
    if request.headers().get(header::IF_NONE_MATCH) == Some(&*ETAG) {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }

    let mime = mime_guess::from_path(path).first_or_octet_stream();
    if let Ok(value) = HeaderValue::from_str(mime.as_ref()) {
        headers.insert(header::CONTENT_TYPE, value);
    }

    // `cargo leptos build --precompress` leaves .br and .gz next to each file.
    let accepted = request
        .headers()
        .get(header::ACCEPT_ENCODING)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    for (encoding, extension) in [("br", "br"), ("gzip", "gz")] {
        if accepted.split(',').any(|item| accepts(item, encoding))
            && let Some(packed) = SITE.get_file(format!("{path}.{extension}"))
        {
            headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static(encoding));
            return (headers, packed.contents()).into_response();
        }
    }
    (headers, file.contents()).into_response()
}

#[cfg(test)]
mod tests {
    use super::accepts;

    #[test]
    fn accept_encoding_items_may_carry_a_weight() {
        assert!(accepts(" br", "br"));
        assert!(accepts("gzip;q=0.8", "gzip"));
        assert!(!accepts("br;q=0", "br"));
        assert!(!accepts("zstd", "br"));
    }
}
