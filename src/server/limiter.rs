//! Limits how often, and how many times at once, somebody may do something.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/// Addresses remembered at once, well under 1 MB. An attacker who can use more
/// than this many needs no help from a forgotten one.
const MAX_ADDRESSES: usize = 4096;

/// One token bucket per address: `burst` uses at once, refilled over `period`.
///
/// Nothing is stored outside the process or logged.
pub struct Limiter {
    burst: f64,
    per_second: f64,
    buckets: Mutex<HashMap<IpAddr, Bucket>>,
}

struct Bucket {
    tokens: f64,
    at: Instant,
}

impl Limiter {
    pub fn new(burst: u32, period: Duration) -> Self {
        Self {
            burst: f64::from(burst),
            per_second: f64::from(burst) / period.as_secs_f64(),
            buckets: Mutex::default(),
        }
    }

    /// Counts one use, or returns how many seconds to wait before the next.
    pub fn take(&self, address: IpAddr) -> Result<(), u32> {
        self.take_at(address, Instant::now())
    }

    fn take_at(&self, address: IpAddr, now: Instant) -> Result<(), u32> {
        let mut buckets = self.buckets.lock().unwrap_or_else(PoisonError::into_inner);
        if !buckets.contains_key(&address) && buckets.len() >= MAX_ADDRESSES {
            self.make_room(&mut buckets, now);
        }
        let bucket = buckets.entry(address).or_insert(Bucket {
            tokens: self.burst,
            at: now,
        });
        bucket.tokens = self.tokens(bucket, now);
        bucket.at = now;
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            return Ok(());
        }
        Err(((1.0 - bucket.tokens) / self.per_second).ceil() as u32)
    }

    fn tokens(&self, bucket: &Bucket, now: Instant) -> f64 {
        let elapsed = now.saturating_duration_since(bucket.at).as_secs_f64();
        (bucket.tokens + elapsed * self.per_second).min(self.burst)
    }

    /// A full bucket says nothing that a new one would not. When all are in use,
    /// the one idle for longest goes.
    fn make_room(&self, buckets: &mut HashMap<IpAddr, Bucket>, now: Instant) {
        buckets.retain(|_, bucket| self.tokens(bucket, now) < self.burst);
        if buckets.len() >= MAX_ADDRESSES
            && let Some(oldest) = buckets
                .iter()
                .min_by_key(|(_, bucket)| bucket.at)
                .map(|(address, _)| *address)
        {
            buckets.remove(&oldest);
        }
    }
}

/// How many of something each client may have under way. The next ones wait their turn.
pub struct Slots {
    each: usize,
    /// Only clients that have something under way or are waiting.
    clients: LazyLock<Mutex<HashMap<String, Arc<Semaphore>>>>,
}

impl Slots {
    /// How long to wait for one of one's own to finish.
    pub const WAIT: Duration = Duration::from_secs(20);

    pub const fn new(each: usize) -> Self {
        Self {
            each,
            clients: LazyLock::new(Mutex::default),
        }
    }

    /// Waits for a slot, which is free again when the result is dropped. `None` when the
    /// others of `client` take too long.
    pub async fn take(&self, client: String) -> Option<OwnedSemaphorePermit> {
        let slots = {
            let mut clients = self.clients.lock().unwrap_or_else(PoisonError::into_inner);
            clients.retain(|_, slots| Arc::strong_count(slots) > 1);
            clients
                .entry(client)
                .or_insert_with(|| Arc::new(Semaphore::new(self.each)))
                .clone()
        };
        tokio::time::timeout(Self::WAIT, slots.acquire_owned())
            .await
            .ok()?
            .ok()
    }
}

/// The address a request is counted under.
///
/// `X-Forwarded-For` is only believed when the peer is a proxy on this machine,
/// and then only its last entry: the proxy appends the address it saw, and
/// everything to the left is whatever the client sent. An IPv6 customer controls
/// a whole /64, so those count as one.
pub fn client_address(peer: Option<SocketAddr>, headers: &HeaderMap) -> IpAddr {
    let peer = peer.map_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED), |p| p.ip().to_canonical());
    let forwarded = headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()
        .filter(|_| peer.is_loopback())
        .and_then(|line| line.to_str().ok())
        .and_then(|line| line.rsplit(',').next())
        .and_then(|entry| entry.trim().parse::<IpAddr>().ok());
    match forwarded.unwrap_or(peer).to_canonical() {
        IpAddr::V6(ip) => {
            let [a, b, c, d, ..] = ip.segments();
            Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0).into()
        }
        v4 => v4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn each_client_has_its_own_slots_and_gets_them_back() {
        static SLOTS: Slots = Slots::new(2);
        let first = SLOTS.take("a".into()).await;
        let second = SLOTS.take("a".into()).await;
        assert!(first.is_some() && second.is_some());
        assert!(SLOTS.take("a".into()).await.is_none());
        assert!(SLOTS.take("b".into()).await.is_some());
        let (third, ()) = tokio::join!(SLOTS.take("a".into()), async { drop(first) });
        assert!(third.is_some());
        drop((second, third));
        drop(SLOTS.take("b".into()).await);
        assert!(!SLOTS.clients.lock().unwrap().contains_key("a"));
    }

    const MINUTE: Duration = Duration::from_secs(60);

    fn address(n: u32) -> IpAddr {
        Ipv4Addr::from_bits(n).into()
    }

    #[test]
    fn a_burst_is_allowed_and_then_refills_with_time() {
        let limiter = Limiter::new(3, MINUTE);
        let start = Instant::now();
        for _ in 0..3 {
            assert!(limiter.take_at(address(1), start).is_ok());
        }
        assert_eq!(limiter.take_at(address(1), start), Err(20));
        assert!(limiter.take_at(address(2), start).is_ok(), "others go on");

        let later = start + Duration::from_secs(21);
        assert!(limiter.take_at(address(1), later).is_ok());
        assert!(limiter.take_at(address(1), later).is_err());
    }

    #[test]
    fn memory_is_bounded_and_the_busiest_stay_limited() {
        let limiter = Limiter::new(1, MINUTE);
        let start = Instant::now();
        for n in 0..2 * MAX_ADDRESSES as u32 {
            let now = start + Duration::from_micros(n.into());
            let _ = limiter.take_at(address(u32::MAX), now);
            let _ = limiter.take_at(address(n), now);
        }
        assert!(limiter.buckets.lock().unwrap().len() <= MAX_ADDRESSES);
        let now = start + Duration::from_secs(1);
        assert!(limiter.take_at(address(u32::MAX), now).is_err());
    }

    fn seen(peer: &str, forwarded: &[&str]) -> String {
        let mut headers = HeaderMap::new();
        for line in forwarded {
            headers.append("x-forwarded-for", line.parse().unwrap());
        }
        client_address(Some(peer.parse().unwrap()), &headers).to_string()
    }

    #[test]
    fn a_forwarded_address_needs_a_proxy_on_this_machine() {
        assert_eq!(seen("127.0.0.1:9", &["203.0.113.7"]), "203.0.113.7");
        assert_eq!(seen("[::1]:9", &["203.0.113.7"]), "203.0.113.7");
        assert_eq!(
            seen("[::ffff:127.0.0.1]:9", &["203.0.113.7"]),
            "203.0.113.7"
        );
        assert_eq!(seen("198.51.100.2:9", &["203.0.113.7"]), "198.51.100.2");
        assert_eq!(seen("127.0.0.1:9", &[]), "127.0.0.1");
    }

    #[test]
    fn forged_entries_are_ignored() {
        assert_eq!(
            seen("127.0.0.1:9", &["1.1.1.1, 2.2.2.2, 203.0.113.7"]),
            "203.0.113.7"
        );
        assert_eq!(
            seen("127.0.0.1:9", &["1.1.1.1", "203.0.113.7"]),
            "203.0.113.7"
        );
        // Never fall back to an entry further left.
        assert_eq!(seen("127.0.0.1:9", &["1.1.1.1, nonsense"]), "127.0.0.1");
        assert_eq!(seen("127.0.0.1:9", &["1.1.1.1", ""]), "127.0.0.1");
    }

    #[test]
    fn ipv6_counts_by_network() {
        let a = seen("127.0.0.1:9", &["2001:db8:1:2:aaaa::1"]);
        assert_eq!(a, "2001:db8:1:2::");
        assert_eq!(a, seen("127.0.0.1:9", &["2001:db8:1:2:bbbb::9"]));
        assert_ne!(a, seen("127.0.0.1:9", &["2001:db8:1:3::1"]));
        assert_eq!(seen("127.0.0.1:9", &["::ffff:203.0.113.7"]), "203.0.113.7");
    }
}
