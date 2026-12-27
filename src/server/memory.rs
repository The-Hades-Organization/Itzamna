//! Shares out the memory that requests need, so that all of them together fit in a small
//! server. What does not fit waits its turn, and is refused if that takes too long.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use futures_util::stream;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, SemaphorePermit};

use crate::api::ApiError;

const MB: u32 = 1024;

/// How long to wait for a share.
pub const WAIT: Duration = Duration::from_secs(20);

/// Up to here a body or an answer is small, and does not wait for the large ones.
const SMALL_BODY_KB: u32 = 64;
const SMALL_ANSWER_KB: u32 = 1024;

/// Bodies on their way in. Guests and people who are signed in do not share theirs.
pub static BODIES: Pair = Pair::new(SMALL_BODY_KB, (12 * MB, 4 * MB), (32 * MB, 16 * MB));
pub static GUEST_BODIES: Pair = Pair::new(SMALL_BODY_KB, (6 * MB, 2 * MB), (12 * MB, 4 * MB));

/// Answers on their way out.
static ANSWERS: Pair = Pair::new(SMALL_ANSWER_KB, (24 * MB, 2 * MB), (32 * MB, 8 * MB));

/// Answers that are ready and wait for room in [`ANSWERS`]. There is no line for this one.
static WAITING: Budget = Budget::new(16 * MB, 8 * MB);

/// Pages being read, changed or rendered. Nobody holds this while waiting for a client, so
/// one of them may use all of it.
static WORK: Budget = Budget::new(48 * MB, 48 * MB);

/// Requests that take a page out of the database. It is in memory from then on, before
/// anybody knows how much of [`WORK`] it needs.
static READING: Budget = Budget::new(4, 2);

/// Parts of a page the server takes. A page of 20 KB has some 2,000.
const MAX_PARTS: usize = 12_000;

/// An amount of something, usually KB, of which each client gets a part.
pub struct Budget {
    all: Semaphore,
    each: u32,
    /// Only clients that have a share or are waiting for one.
    clients: LazyLock<Mutex<HashMap<String, Arc<Semaphore>>>>,
}

/// Goes back to the [`Budget`] when it is dropped.
pub struct Share {
    _all: SemaphorePermit<'static>,
    _own: OwnedSemaphorePermit,
}

impl Budget {
    pub const fn new(all: u32, each: u32) -> Self {
        Self {
            all: Semaphore::const_new(all as usize),
            each,
            clients: LazyLock::new(Mutex::default),
        }
    }

    /// Waits up to `wait` for `amount`. Whoever asks for more than one client may have gets
    /// that much, and so has nothing else at the same time.
    pub async fn take(
        &'static self,
        client: &str,
        amount: u32,
        wait: Duration,
    ) -> Result<Share, ApiError> {
        let amount = amount.min(self.each);
        let own = {
            let mut clients = self.clients.lock().unwrap_or_else(PoisonError::into_inner);
            clients.retain(|_, own| Arc::strong_count(own) > 1);
            clients
                .entry(client.into())
                .or_insert_with(|| Arc::new(Semaphore::new(self.each as usize)))
                .clone()
        };
        let share = async {
            // First its own, so that one client never waits in the line of everybody for
            // something that it holds itself.
            let own = own.acquire_many_owned(amount).await.ok()?;
            let all = self.all.acquire_many(amount).await.ok()?;
            Some(Share {
                _all: all,
                _own: own,
            })
        };
        let share = tokio::time::timeout(wait, share).await.ok().flatten();
        share.ok_or(ApiError::RateLimited {
            retry_after_secs: WAIT.as_secs() as u32,
        })
    }
}

/// Two budgets in KB, so that what is small never waits for what is large.
pub struct Pair {
    up_to: u32,
    small: Budget,
    large: Budget,
}

impl Pair {
    /// Each budget is the total and what one client may have of it.
    const fn new(up_to: u32, small: (u32, u32), large: (u32, u32)) -> Self {
        Self {
            up_to,
            small: Budget::new(small.0, small.1),
            large: Budget::new(large.0, large.1),
        }
    }

    pub async fn take(&'static self, client: &str, bytes: usize) -> Result<Share, ApiError> {
        self.budget(bytes).take(client, kb(bytes), WAIT).await
    }

    fn budget(&'static self, bytes: usize) -> &'static Budget {
        if kb(bytes) <= self.up_to {
            &self.small
        } else {
            &self.large
        }
    }
}

fn kb(bytes: usize) -> u32 {
    u32::try_from(bytes.div_ceil(1024)).unwrap_or(u32::MAX)
}

/// Bytes that keep a share until they were sent. The server lets go of a body when the end
/// of it is still waiting to leave, so the body cannot be what keeps it.
pub fn charged(bytes: impl AsRef<[u8]> + Send + 'static, share: Arc<Share>) -> Bytes {
    struct Charged<T> {
        bytes: T,
        _share: Arc<Share>,
    }
    impl<T: AsRef<[u8]>> AsRef<[u8]> for Charged<T> {
        fn as_ref(&self) -> &[u8] {
            self.bytes.as_ref()
        }
    }
    Bytes::from_owner(Charged {
        bytes,
        _share: share,
    })
}

/// A body that is already whole in memory, once there is room for it to wait there.
pub async fn answer(client: &str, bytes: Bytes) -> Result<Body, ApiError> {
    let (budget, kb) = (ANSWERS.budget(bytes.len()), kb(bytes.len()));
    let share = match budget.take(client, kb, Duration::ZERO).await {
        Ok(share) => share,
        Err(_) => {
            // The answer is already in memory, so waiting has a limit of its own.
            let _waiting = WAITING.take(client, kb, Duration::ZERO).await?;
            budget.take(client, kb, WAIT).await?
        }
    };
    Ok(Body::from(charged(bytes, Arc::new(share))))
}

/// The memory a request has for reading, changing and rendering pages.
#[derive(Clone)]
pub struct Work {
    client: Arc<str>,
    shares: Arc<Mutex<Vec<Share>>>,
}

impl Work {
    pub fn new(client: &str) -> Self {
        Self {
            client: client.into(),
            shares: Arc::default(),
        }
    }

    /// Waits for a turn to take a page out of the database, which lasts until there is
    /// room for the page or the turn is dropped. Gives back what it had, as
    /// [`Self::reserve`] does.
    pub async fn turn(&self) -> Result<Share, ApiError> {
        self.finish();
        READING.take(&self.client, 1, WAIT).await
    }

    /// Waits for what it takes to handle the page in `json`.
    ///
    /// Gives back what it had for another page, such as the small one that a request to
    /// open a page counts as. Requests that keep a part while they wait for the rest would
    /// wait for each other, or for themselves.
    pub async fn reserve(&self, json: &[u8]) -> Result<Share, ApiError> {
        self.finish();
        // Measured: rendering takes some 4 KB for each part.
        let parts = u32::try_from(parts(json)).unwrap_or(u32::MAX);
        let cost = kb(json.len())
            .saturating_mul(4)
            .saturating_add(parts.saturating_mul(5));
        WORK.take(&self.client, cost, WAIT).await
    }

    /// Keeps `share` until the answer is ready.
    pub fn keep(&self, share: Share) {
        let mut shares = self.shares.lock().unwrap_or_else(PoisonError::into_inner);
        shares.push(share);
    }

    /// Gives everything back.
    pub fn finish(&self) {
        let mut shares = self.shares.lock().unwrap_or_else(PoisonError::into_inner);
        shares.clear();
    }

    /// Finishes the answer before the client starts to receive it. Rendering a page takes
    /// more memory than the page does afterwards, and none of it has to wait for a client.
    pub async fn finish_with(&self, response: Response) -> Response {
        let is_page = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|kind| {
                kind.starts_with("text/html") || kind.starts_with("application/json")
            });
        if !is_page {
            self.finish();
            return response;
        }
        let (parts, body) = response.into_parts();
        let whole = axum::body::to_bytes(body, usize::MAX).await;
        self.finish();
        let body = match whole {
            Ok(bytes) if bytes.is_empty() => Ok(Body::empty()),
            Ok(bytes) => answer(&self.client, bytes).await,
            Err(e) => Err(ApiError::internal(e)),
        };
        match body {
            Ok(body) => Response::from_parts(parts, body),
            Err(e) => e.into_response(),
        }
    }
}

/// How many values, names and lists `json` has, without reading it.
fn parts(json: &[u8]) -> usize {
    let (mut parts, mut in_text, mut escaped) = (0, false, false);
    for byte in json {
        match byte {
            _ if escaped => escaped = false,
            b'\\' if in_text => escaped = true,
            b'"' => in_text = !in_text,
            b',' | b':' | b'[' | b'{' if !in_text => parts += 1,
            _ => {}
        }
    }
    parts
}

/// Refuses a page with more parts than the server can show.
pub fn check_parts(json: &[u8]) -> Result<(), ApiError> {
    if parts(json) > MAX_PARTS {
        return Err(ApiError::PageTooComplex);
    }
    Ok(())
}

/// A body made of what `next` returns, until it returns nothing. It gets how much was sent.
pub fn pieces<F>(next: impl FnMut(usize) -> F + Send + 'static) -> Body
where
    F: Future<Output = std::io::Result<Option<Bytes>>> + Send + 'static,
{
    Body::from_stream(stream::try_unfold(
        (0, next),
        |(sent, mut next)| async move {
            let bytes = next(sent).await?;
            Ok::<_, std::io::Error>(bytes.map(|bytes| {
                let sent = sent + bytes.len();
                (bytes, (sent, next))
            }))
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn each_client_has_a_part_and_gets_it_back() {
        static BUDGET: Budget = Budget::new(3, 2);
        let first = BUDGET.take("a", 1, WAIT).await;
        let second = BUDGET.take("a", 1, WAIT).await;
        assert!(first.is_ok() && second.is_ok());
        assert!(BUDGET.take("a", 1, WAIT).await.is_err());

        // The next client has a part of its own, but there is only one left of everything.
        let other = BUDGET.take("b", 1, WAIT).await;
        assert!(other.is_ok());
        assert!(BUDGET.take("b", 1, WAIT).await.is_err());
        let (more, ()) = tokio::join!(BUDGET.take("b", 1, WAIT), async { drop(first) });
        assert!(more.is_ok());

        drop((second, other, more));
        // More than a client may have is all that it may have.
        assert!(BUDGET.take("b", 50, WAIT).await.is_ok());
        assert!(!BUDGET.clients.lock().unwrap().contains_key("a"));
        assert_eq!(BUDGET.all.available_permits(), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn small_ones_do_not_wait_for_large_ones() {
        static PAIR: Pair = Pair::new(1, (1, 1), (10, 10));
        let large = PAIR.take("a", 10 * 1024).await;
        assert!(large.is_ok());
        assert!(PAIR.take("a", 2 * 1024).await.is_err());
        assert!(PAIR.take("a", 1024).await.is_ok());
    }

    #[tokio::test(start_paused = true)]
    async fn few_answers_wait_for_room() {
        let megabytes = |mb: usize| Bytes::from(vec![0; mb << 20]);
        // All that one client may have, until it receives something.
        let first = answer("a", megabytes(8)).await.ok().unwrap();
        let start = tokio::time::Instant::now();
        let (second, third, ()) = tokio::join!(
            answer("a", megabytes(8)),
            async {
                let third = answer("a", megabytes(8)).await;
                assert!(start.elapsed() < WAIT / 2, "it waited");
                third
            },
            async {
                tokio::time::sleep(WAIT / 2).await;
                drop(first);
            }
        );
        assert!(second.is_ok());
        assert!(third.is_err());
    }

    #[tokio::test(start_paused = true)]
    async fn pages_leave_the_database_in_turns() {
        let work = Work::new("somebody who reads");
        let (first, second) = (work.turn().await, work.turn().await);
        assert!(first.is_ok() && second.is_ok());
        assert!(work.turn().await.is_err());
        drop(first);
        assert!(work.turn().await.is_ok());
    }

    #[tokio::test]
    async fn bytes_keep_their_share_until_they_are_gone() {
        static BUDGET: Budget = Budget::new(1, 1);
        let share = BUDGET.take("a", 1, WAIT).await.ok().unwrap();
        let bytes = charged(vec![1, 2, 3], Arc::new(share));
        let end = bytes.slice(2..);
        drop(bytes);
        assert_eq!(BUDGET.all.available_permits(), 0);
        assert_eq!(&end[..], [3]);
        drop(end);
        assert_eq!(BUDGET.all.available_permits(), 1);
    }

    #[test]
    fn parts_are_counted_outside_text() {
        assert_eq!(parts(br#"{"a":[1,2],"b":"{[,:"}"#), 6);
        assert_eq!(parts(br#"["\",,",""]"#), 2);
        let starter = pb_model::Document::starter_in(pb_model::Locale::En);
        let json = serde_json::to_vec(&starter).unwrap();
        assert!(parts(&json) * 20 < MAX_PARTS, "{}", parts(&json));
        assert_eq!(check_parts(&json), Ok(()));
        let long = b"\"\",".repeat(MAX_PARTS + 1);
        assert_eq!(check_parts(&long), Err(ApiError::PageTooComplex));
    }
}
