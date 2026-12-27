//! The download of the generated project.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use axum::Extension;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use futures_util::stream;
use pb_export::{ExportOptions, export_zip, slug};
use pb_model::{Document, ReadError};
use tokio::sync::{Semaphore, SemaphorePermit, mpsc};

use super::Access;
use super::memory::answer;
use super::store::{Images, StoredImage};
use crate::api::ApiError;

/// Exports being built right now. Each one is a burst of CPU and holds the
/// whole project in memory, and the server is small.
static EXPORTS: Semaphore = Semaphore::const_new(2);

/// Megabytes of images in exports being built or sent. A project alone is small, but
/// images stay in memory for as long as the browser takes to receive them.
static IMAGE_MEMORY: Semaphore = Semaphore::const_new(MAX_IMAGES_MB as usize);

/// The most that the images of one export may take.
const MAX_IMAGES_MB: u32 = 64;

/// Who has an export with images under way. Each has one at a time, so that a few that
/// never read their download cannot take [`IMAGE_MEMORY`] from everybody.
static WITH_IMAGES: Mutex<Option<HashSet<String>>> = Mutex::new(None);

/// How long an export waits for the memory of others, a browser may take without
/// reading anything, and a whole download may last.
const WAIT: Duration = Duration::from_secs(20);
const STALLED: Duration = Duration::from_secs(30);
const DOWNLOAD: Duration = Duration::from_secs(5 * 60);

/// Serves the project generated from a stored page, as an ordinary link.
pub async fn stored(
    Path(file): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    Extension(access): Extension<Access>,
) -> Result<Response, ApiError> {
    let id = file.strip_suffix(".zip").ok_or(ApiError::NotFound)?;
    let open = access.find(id).await?.ok_or(ApiError::NotFound)?;
    zip(open.doc, &params, &access).await
}

/// Serves the project generated from the page in the body.
///
/// This is what the button of the editor calls. Nothing is stored, so it works
/// without an account, and also when the page cannot be saved: whatever happens to
/// the server, people can take their work with them.
pub async fn sent(
    Query(params): Query<HashMap<String, String>>,
    Extension(access): Extension<Access>,
    body: Bytes,
) -> Result<Response, ApiError> {
    let doc = Document::from_json(&body).map_err(|e| match e {
        ReadError::Newer { .. } => ApiError::NewerFormat,
        ReadError::Invalid(_) => ApiError::InvalidPage,
    })?;
    zip(doc, &params, &access).await
}

async fn zip(
    doc: Document,
    params: &HashMap<String, String>,
    access: &Access,
) -> Result<Response, ApiError> {
    let options = ExportOptions {
        hosting: params.get("hosting").is_some_and(|v| v == "1"),
    };
    let headers = [
        (header::CONTENT_TYPE, "application/zip".to_string()),
        (
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}.zip\"", slug(&doc.name)),
        ),
    ];

    // Only the images of whoever is asking. The address of somebody else's stays in the
    // page, and leads nowhere.
    let (images, memory) = match access.pages() {
        Ok(pages) => {
            let images = pages.images();
            let used = images.used_by(&doc).await?;
            let memory = if used.is_empty() {
                None
            } else {
                let turn = Turn::take(access.client().into())?;
                // This may wait for the downloads of others.
                access.work().finish();
                Some((turn, reserve(&used).await?))
            };
            (Some((images, used)), memory)
        }
        Err(_) => (None, None),
    };

    let permit = EXPORTS.acquire().await.map_err(ApiError::internal)?;
    let server = tokio::runtime::Handle::current();
    // Compressing takes milliseconds of pure CPU, long enough to stall the
    // other requests on this worker. The permits go along, because this goes on even
    // when the browser gives up and the request is dropped.
    let (bytes, memory) = tokio::task::spawn_blocking(move || {
        let images = images
            .into_iter()
            .flat_map(|(images, used)| read_all(images, used, server.clone()));
        let bytes = export_zip(&doc, options, images);
        drop(permit);
        bytes.map(|bytes| (bytes, memory))
    })
    .await
    .map_err(|e| ApiError::internal(format!("export panicked: {e}")))?
    .map_err(|e| ApiError::internal(format!("export failed: {e}")))?;

    Ok(match memory {
        None => {
            // This may wait for a client that is slow to receive.
            access.work().finish();
            let body = answer(access.client(), bytes.into()).await?;
            (headers, body).into_response()
        }
        Some(memory) => {
            // Without the length, a download cut short would look complete.
            let length = [(header::CONTENT_LENGTH, bytes.len())];
            (headers, length, send(bytes.into(), memory)).into_response()
        }
    })
}

/// The only export with images that somebody may have at a time, until it is dropped.
struct Turn(String);

impl Turn {
    fn take(client: String) -> Result<Self, ApiError> {
        let mut busy = WITH_IMAGES.lock().unwrap_or_else(PoisonError::into_inner);
        if busy.get_or_insert_default().insert(client.clone()) {
            Ok(Self(client))
        } else {
            Err(ApiError::RateLimited {
                retry_after_secs: WAIT.as_secs() as u32,
            })
        }
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut busy = WITH_IMAGES.lock().unwrap_or_else(PoisonError::into_inner);
        busy.get_or_insert_default().remove(&self.0);
    }
}

/// Waits until there is memory for `images`.
async fn reserve(images: &[StoredImage]) -> Result<SemaphorePermit<'static>, ApiError> {
    let total: i64 = images.iter().map(|image| image.space).sum();
    let mb = u32::try_from(total / (1024 * 1024) + 1).unwrap_or(u32::MAX);
    if mb > MAX_IMAGES_MB {
        return Err(ApiError::ExportTooLarge {
            limit_mb: MAX_IMAGES_MB,
        });
    }
    match tokio::time::timeout(WAIT, IMAGE_MEMORY.acquire_many(mb)).await {
        Ok(permit) => permit.map_err(ApiError::internal),
        Err(_) => Err(ApiError::RateLimited {
            retry_after_secs: WAIT.as_secs() as u32,
        }),
    }
}

/// Reads the images one by one as the zip asks for them, from a thread that may block.
fn read_all(
    images: Images,
    used: Vec<StoredImage>,
    server: tokio::runtime::Handle,
) -> impl Iterator<Item = std::io::Result<(String, Vec<u8>)>> {
    used.into_iter().filter_map(move |image| {
        let bytes = server.block_on(images.bytes(&image));
        let bytes = bytes.map_err(std::io::Error::other).transpose()?;
        Some(bytes.map(|bytes| (image.path(), bytes)))
    })
}

/// A body that gives its memory back when it was sent, or when the browser stops
/// reading. It runs in a task of its own because nothing asks a body for more while a
/// connection is stuck.
fn send(bytes: Bytes, memory: impl Send + 'static) -> Body {
    const CHUNK: usize = 256 * 1024;
    let (sender, receiver) = mpsc::channel::<std::io::Result<Bytes>>(1);
    tokio::spawn(async move {
        let _memory = memory;
        let _ = tokio::time::timeout(DOWNLOAD, async {
            let mut left = bytes;
            while !left.is_empty() {
                // A copy, because a slice would keep the whole zip in memory for as long as
                // the connection holds it.
                let chunk = Bytes::copy_from_slice(&left.split_to(CHUNK.min(left.len())));
                if sender.send_timeout(Ok(chunk), STALLED).await.is_err() {
                    break;
                }
            }
        })
        .await;
    });
    Body::from_stream(stream::unfold(receiver, |mut receiver| async {
        receiver.recv().await.map(|chunk| (chunk, receiver))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_has_one_export_with_images_at_a_time() {
        let first = Turn::take("turn-a".into()).ok().unwrap();
        assert!(Turn::take("turn-a".into()).is_err());
        assert!(Turn::take("turn-b".into()).is_ok());
        drop(first);
        assert!(Turn::take("turn-a".into()).is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn a_browser_that_stops_reading_gives_the_memory_back() {
        static MEMORY: Semaphore = Semaphore::const_new(1);
        let zip = Bytes::from(vec![7; 1_000_000]);

        let body = send(zip.clone(), MEMORY.acquire().await.unwrap());
        assert_eq!(axum::body::to_bytes(body, usize::MAX).await.unwrap(), zip);
        drop(MEMORY.acquire().await.unwrap());

        let stuck = send(zip, MEMORY.acquire().await.unwrap());
        assert!(MEMORY.try_acquire().is_err());
        let again = tokio::time::timeout(2 * STALLED, MEMORY.acquire()).await;
        assert!(again.is_ok(), "the memory is still taken");
        drop(stuck);
    }
}
