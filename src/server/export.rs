//! The download of the generated project.

use std::collections::HashMap;

use axum::Extension;
use axum::body::Bytes;
use axum::extract::{Path, Query};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use pb_export::{ExportOptions, export_zip, slug};
use pb_model::{Document, ReadError};
use tokio::sync::Semaphore;

use super::Access;
use crate::api::ApiError;

/// Exports being built right now. Each one is a burst of CPU and holds the
/// whole project in memory, and the server is small.
static EXPORTS: Semaphore = Semaphore::const_new(2);

/// Serves the project generated from a stored page, as an ordinary link.
pub async fn stored(
    Path(file): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    Extension(access): Extension<Access>,
) -> Result<Response, ApiError> {
    let id = file.strip_suffix(".zip").ok_or(ApiError::NotFound)?;
    // Before reading the page, so that the ones waiting do not pile up in memory.
    let _permit = EXPORTS.acquire().await.map_err(ApiError::internal)?;
    let open = access.find(id).await?.ok_or(ApiError::NotFound)?;
    zip(open.doc, &params).await
}

/// Serves the project generated from the page in the body.
///
/// This is what the button of the editor calls. Nothing is stored, so it works
/// without an account, and also when the page cannot be saved: whatever happens to
/// the server, people can take their work with them.
pub async fn sent(
    Query(params): Query<HashMap<String, String>>,
    body: Bytes,
) -> Result<Response, ApiError> {
    let doc = Document::from_json(&body).map_err(|e| match e {
        ReadError::Newer { .. } => ApiError::NewerFormat,
        ReadError::Invalid(_) => ApiError::InvalidPage,
    })?;
    let _permit = EXPORTS.acquire().await.map_err(ApiError::internal)?;
    zip(doc, &params).await
}

async fn zip(doc: Document, params: &HashMap<String, String>) -> Result<Response, ApiError> {
    let options = ExportOptions {
        hosting: params.get("hosting").is_some_and(|v| v == "1"),
    };
    let filename = format!("{}.zip", slug(&doc.name));
    // Compressing takes milliseconds of pure CPU, long enough to stall the
    // other requests on this worker.
    let bytes = tokio::task::spawn_blocking(move || export_zip(&doc, options))
        .await
        .map_err(|e| ApiError::internal(format!("export panicked: {e}")))?
        .map_err(|e| ApiError::internal(format!("export failed: {e}")))?;

    Ok((
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        bytes,
    )
        .into_response())
}
