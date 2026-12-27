//! Accepts connections and answers on them. Unlike `axum::serve`, with a limit on how many
//! there are, on what each keeps in memory and on how long it may do nothing.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, Request};
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::server::graceful::{GracefulShutdown, Watcher};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::Sleep;
use tower::ServiceExt;

use super::limiter::{Counter, client_address};

/// Connections open at once. The next ones wait to be accepted. Below the 1,024 files
/// that a process may usually open.
const CONNECTIONS: usize = 800;

/// Connections of one address, unless it is a proxy on this machine.
const CONNECTIONS_EACH: usize = CONNECTIONS / 2;

/// The most that a connection keeps of what it receives, and of what it sends. A request
/// with more than this in its headers is refused.
const BUFFER: usize = 32 * 1024;

/// How long a new connection has to send its first request.
const FIRST_REQUEST: Duration = Duration::from_secs(30);

/// How long a connection stays open without a request. Longer than the 2 minutes of
/// Caddy, which would otherwise send a request on a connection being closed.
const IDLE: Duration = Duration::from_secs(150);

/// How long a client that is behind has to receive [`PROGRESS`] more of an answer.
const STALLED: Duration = Duration::from_secs(60);

/// About 1 KB a second, slower than any connection that can show the editor. An answer
/// that leaves a byte at a time would keep its memory for hours.
const PROGRESS: usize = 64 * 1024;

/// Serves `router` until `stop` ends, and then waits for the requests under way.
pub async fn serve(listener: TcpListener, router: Router, stop: impl Future<Output = ()>) {
    let free = Arc::new(Semaphore::new(CONNECTIONS));
    let addresses = Counter::new(CONNECTIONS_EACH);
    let graceful = GracefulShutdown::new();
    let mut stop = pin!(stop);
    loop {
        let (stream, peer, slot) = tokio::select! {
            accepted = accept(&listener, &free) => accepted,
            () = &mut stop => break,
        };
        let address = peer.ip().to_canonical();
        let own = if address.is_loopback() {
            None
        } else if let Some(own) = addresses.enter(network(address)) {
            Some(own)
        } else {
            continue;
        };
        let (router, watcher) = (router.clone(), graceful.watcher());
        tokio::spawn(async move {
            answer(stream, peer, router, watcher).await;
            drop((slot, own));
        });
    }
    drop(listener);
    graceful.shutdown().await;
}

/// An IPv6 customer controls a whole /64.
fn network(address: IpAddr) -> IpAddr {
    client_address(Some(SocketAddr::new(address, 0)), &Default::default())
}

async fn accept(
    listener: &TcpListener,
    free: &Arc<Semaphore>,
) -> (TcpStream, SocketAddr, OwnedSemaphorePermit) {
    let slot = free.clone().acquire_owned().await;
    let slot = slot.expect("nothing closes the semaphore");
    loop {
        match listener.accept().await {
            Ok((stream, peer)) => return (stream, peer, slot),
            Err(e) if is_of_the_client(&e) => {}
            // Usually too many open files, which only time fixes.
            Err(e) => {
                leptos::logging::error!("cannot accept a connection: {e}");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

fn is_of_the_client(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::ConnectionRefused
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::ConnectionReset
    )
}

async fn answer<S>(stream: S, peer: SocketAddr, router: Router, watcher: Watcher)
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let asked = Arc::new(AtomicBool::new(false));
    let service = service_fn({
        let asked = asked.clone();
        move |request: Request<Incoming>| {
            asked.store(true, Ordering::Relaxed);
            let mut request = request.map(Body::new);
            // Decides whether a forwarded address is believed.
            request.extensions_mut().insert(ConnectInfo(peer));
            router.clone().oneshot(request)
        }
    });
    let connection = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(IDLE)
        .max_buf_size(BUFFER)
        .serve_connection(TokioIo::new(Impatient::new(stream)), service);
    let mut connection = pin!(watcher.watch(connection));
    let first = tokio::time::timeout(FIRST_REQUEST, &mut connection).await;
    if first.is_err() && asked.load(Ordering::Relaxed) {
        // An error is a client that left or that does not speak HTTP.
        let _ = connection.await;
    }
}

/// A connection that fails when the client takes [`STALLED`] to receive [`PROGRESS`].
struct Impatient<S> {
    inner: S,
    /// Since the client fell behind: when to give up, and how much it received.
    behind: Option<(Pin<Box<Sleep>>, usize)>,
}

impl<S> Impatient<S> {
    fn new(inner: S) -> Self {
        Self {
            inner,
            behind: None,
        }
    }

    fn check(
        &mut self,
        cx: &mut Context<'_>,
        result: Poll<io::Result<usize>>,
    ) -> Poll<io::Result<usize>> {
        if let Poll::Ready(result) = result {
            if let (Some((_, received)), Ok(sent)) = (&mut self.behind, &result) {
                *received += sent;
                if *received >= PROGRESS {
                    self.behind = None;
                }
            }
            return Poll::Ready(result);
        }
        let (give_up, _) = self
            .behind
            .get_or_insert_with(|| (Box::pin(tokio::time::sleep(STALLED)), 0));
        match give_up.as_mut().poll(cx) {
            Poll::Ready(()) => Poll::Ready(Err(io::ErrorKind::TimedOut.into())),
            Poll::Pending => Poll::Pending,
        }
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for Impatient<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Impatient<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let result = Pin::new(&mut self.inner).poll_write(cx, buf);
        self.check(cx, result)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let result = Pin::new(&mut self.inner).poll_write_vectored(cx, bufs);
        self.check(cx, result)
    }

    fn is_write_vectored(&self) -> bool {
        self.inner.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        // hyper only gets here after it wrote everything it had.
        self.behind = None;
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

#[cfg(test)]
mod tests {
    use axum::routing::get;
    use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};
    use tokio::time::{Instant, timeout};

    use super::*;

    const LENGTH: usize = 256 * 1024;
    const REQUEST: &[u8] = b"GET / HTTP/1.1\r\nhost: a\r\n\r\n";

    /// A connection to a server whose answer is larger than what fits on the way.
    fn connect() -> (DuplexStream, tokio::task::JoinHandle<()>) {
        let (client, server) = tokio::io::duplex(1024);
        let router = Router::new().route("/", get(|| async { vec![b'x'; LENGTH] }));
        let peer = SocketAddr::from(([203, 0, 113, 1], 1));
        // Dropping it would start a shutdown.
        let graceful = Box::leak(Box::new(GracefulShutdown::new()));
        let task = tokio::spawn(answer(server, peer, router, graceful.watcher()));
        (client, task)
    }

    #[tokio::test(start_paused = true)]
    async fn a_connection_without_a_request_is_closed() {
        let unfinished: [&[u8]; 2] = [b"", b"GET / HTTP/1.1\r\nx: "];
        for sent in unfinished {
            let (mut client, task) = connect();
            client.write_all(sent).await.unwrap();
            let start = Instant::now();
            task.await.unwrap();
            assert_eq!(start.elapsed().as_secs(), FIRST_REQUEST.as_secs());
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_client_that_stops_receiving_is_given_up() {
        let (mut client, task) = connect();
        client.write_all(REQUEST).await.unwrap();
        // Slow, but receiving.
        let mut some = [0; PROGRESS / 2];
        for _ in 0..5 {
            tokio::time::sleep(STALLED / 3).await;
            client.read_exact(&mut some).await.unwrap();
        }
        assert!(!task.is_finished());
        assert!(timeout(STALLED * 2, task).await.is_ok(), "still open");
    }

    #[tokio::test(start_paused = true)]
    async fn a_client_that_receives_next_to_nothing_is_given_up() {
        let (mut client, task) = connect();
        client.write_all(REQUEST).await.unwrap();
        let trickle = async {
            while client.read_u8().await.is_ok() {
                tokio::time::sleep(STALLED / 10).await;
            }
        };
        tokio::select! {
            ended = timeout(STALLED * 2, task) => assert!(ended.is_ok(), "still open"),
            () = trickle => {}
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_connection_can_wait_for_its_next_request() {
        let (mut client, task) = connect();
        for _ in 0..3 {
            client.write_all(REQUEST).await.unwrap();
            let mut received = 0;
            while received < LENGTH {
                let mut some = [0; 4096];
                let read = client.read(&mut some).await.unwrap();
                assert!(read > 0, "closed after {received} bytes");
                received += some[..read].iter().filter(|byte| **byte == b'x').count();
            }
            tokio::time::sleep(Duration::from_secs(125)).await;
        }
        assert!(timeout(IDLE, task).await.is_ok(), "still open");
    }

    #[tokio::test(start_paused = true)]
    async fn headers_have_a_limit() {
        let (mut client, task) = connect();
        let mut request = b"GET / HTTP/1.1\r\nx: ".to_vec();
        request.resize(2 * BUFFER, b'a');
        // It is cut off before the end.
        let _ = client.write_all(&request).await;
        let mut start = [0; 12];
        client.read_exact(&mut start).await.unwrap();
        assert_eq!(&start, b"HTTP/1.1 431");
        drop(client);
        task.await.unwrap();
    }
}
