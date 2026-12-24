// The editor's view tree nests `View<View<...>>` deep enough to blow the default
// limit of 128 when computing layouts. It only shows up with `--release`: in dev
// rustc never monomorphizes that many layers.
#![recursion_limit = "512"]

#[cfg(feature = "embed-site")]
mod embedded;

#[cfg(feature = "ssr")]
fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        // The default is 512, and each thread that allocates keeps memory of its
        // own. File reads and exports are short, so a small pool does not queue.
        .max_blocking_threads(4)
        .build();
    let result = match runtime {
        Ok(runtime) => runtime.block_on(server::run()),
        Err(e) => Err(e.into()),
    };
    if let Err(e) = result {
        eprintln!("itzamna: {e}");
        std::process::exit(1);
    }
}

#[cfg(feature = "ssr")]
mod server {
    use std::collections::HashMap;
    use std::error::Error;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::time::Duration;

    use axum::Router;
    use axum::extract::{DefaultBodyLimit, Path, Query, Request};
    use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
    use axum::middleware::{Next, from_fn};
    use axum::response::{IntoResponse, Response};
    use axum::routing::get;
    use itzamna::api::{db, documents::find_document};
    use itzamna::app::{App, shell};
    use leptos::logging::{error, log};
    use leptos::prelude::*;
    use leptos_axum::{LeptosRoutes, generate_route_list, site_pkg_dir_service};
    use pb_export::{ExportOptions, export_zip, slug};
    use tokio::sync::Semaphore;

    /// Largest accepted request body. A full landing page is some 20 KB of JSON;
    /// the slack is for images pasted as `data:` URLs.
    const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

    /// How long open requests get to finish after a shutdown signal.
    const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);

    pub async fn run() -> Result<(), Box<dyn Error>> {
        let db_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/page-builder.db".to_string());
        db::init(&db_url)
            .await
            .map_err(|e| format!("cannot open database {db_url}: {e}"))?;

        let mut options = get_configuration(None)?.leptos_options;
        let (host, port) = (env_var("HOST"), env_var("PORT"));
        options.site_addr = listen_addr(options.site_addr, host.as_deref(), port.as_deref())?;
        let addr = options.site_addr;

        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|e| format!("cannot listen on {addr}: {e}"))?;
        log!("listening on http://{addr}");

        let (stopping, mut stopped) = tokio::sync::watch::channel(());
        let serve = axum::serve(listener, router(options)).with_graceful_shutdown(async move {
            shutdown_signal().await;
            log!("shutting down");
            let _ = stopping.send(());
        });
        tokio::select! {
            result = serve => result?,
            // One stalled client must not hold the process until systemd kills it.
            () = async {
                let _ = stopped.changed().await;
                tokio::time::sleep(SHUTDOWN_GRACE).await;
            } => log!("some requests did not finish in time"),
        }

        db::close().await;
        Ok(())
    }

    fn env_var(name: &str) -> Option<String> {
        std::env::var(name).ok().filter(|v| !v.is_empty())
    }

    /// Where to listen.
    ///
    /// Hosting platforms (Render, Fly, Railway...) pick the port and announce it in
    /// `PORT`. It beats the configured address, and on its own it implies every
    /// interface, because loopback is unreachable from outside a container. `HOST`
    /// overrides the interface: behind a reverse proxy on the same machine it
    /// should be `127.0.0.1`.
    ///
    /// Invalid values are errors. Ignoring a typo in `HOST` would expose to the
    /// network a server meant to be private.
    fn listen_addr(
        configured: SocketAddr,
        host: Option<&str>,
        port: Option<&str>,
    ) -> Result<SocketAddr, String> {
        let mut addr = configured;
        if let Some(port) = port {
            let port = port
                .parse()
                .map_err(|_| format!("PORT is not a port number: {port:?}"))?;
            addr = SocketAddr::from((Ipv4Addr::UNSPECIFIED, port));
        }
        if let Some(host) = host {
            let ip: IpAddr = host
                .parse()
                .map_err(|_| format!("HOST is not an IP address: {host:?}"))?;
            addr.set_ip(ip);
        }
        Ok(addr)
    }

    /// Resolves on SIGTERM (systemd, Docker) or Ctrl+C.
    async fn shutdown_signal() {
        let interrupt = async {
            let _ = tokio::signal::ctrl_c().await;
        };
        #[cfg(unix)]
        let terminate = async {
            use tokio::signal::unix::{SignalKind, signal};
            match signal(SignalKind::terminate()) {
                Ok(mut signal) => {
                    signal.recv().await;
                }
                Err(_) => std::future::pending().await,
            }
        };
        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        tokio::select! {
            () = interrupt => {}
            () = terminate => {}
        }
    }

    fn router(options: LeptosOptions) -> Router {
        let routes = generate_route_list(App);
        // The Leptos fallback also serves these files, but it drops the request
        // headers, so it can never answer 304 and every visit downloads the whole
        // wasm again.
        let pkg = Router::new()
            .fallback_service(site_pkg_dir_service(&options))
            .layer(from_fn(revalidate));

        let app = Router::new()
            .route("/export/{file}", get(export))
            .leptos_routes(&options, routes, {
                let options = options.clone();
                move || shell(options.clone())
            })
            .route_service(
                &format!("/{}/{{*file}}", options.site_pkg_dir.trim_matches('/')),
                pkg,
            )
            .fallback(leptos_axum::file_and_error_handler(shell))
            .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
            .with_state(options);
        #[cfg(feature = "embed-site")]
        let app = app.layer(from_fn(crate::embedded::serve));
        app
    }

    /// Lets the browser keep `/pkg` files but makes it check them on every visit.
    ///
    /// The file names carry no hash, so a longer cache could pair new HTML with an
    /// old wasm after a deploy, which breaks hydration. The check uses an `ETag`
    /// and not the modification date, because rolling back to an older build
    /// would look like "not modified since" to a browser that saw the newer one.
    async fn revalidate(mut request: Request, next: Next) -> Response {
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
            *response.body_mut() = axum::body::Body::empty();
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

    /// Exports being built right now. Each one is a burst of CPU and holds the
    /// whole project in memory, and the server is small.
    static EXPORTS: Semaphore = Semaphore::const_new(2);

    /// Serves the generated project as a zip download.
    ///
    /// It is a plain Axum route and not a server function: the browser downloads
    /// the file straight from an `<a download>`, without the zip going through the
    /// server function protocol only to be reassembled on the client.
    async fn export(
        Path(file): Path<String>,
        Query(params): Query<HashMap<String, String>>,
    ) -> Result<Response, (StatusCode, &'static str)> {
        const FAILED: (StatusCode, &str) = (
            StatusCode::INTERNAL_SERVER_ERROR,
            "could not export the page",
        );

        let id = file
            .strip_suffix(".zip")
            .ok_or((StatusCode::NOT_FOUND, "expected /export/{id}.zip"))?;
        // `find_document` already logs the cause of its errors.
        let doc = find_document(id)
            .await
            .map_err(|_| FAILED)?
            .ok_or((StatusCode::NOT_FOUND, "page not found"))?;
        let options = ExportOptions {
            hosting: params.get("hosting").is_some_and(|v| v == "1"),
        };

        let filename = format!("{}.zip", slug(&doc.name));
        let _permit = EXPORTS.acquire().await.map_err(|_| FAILED)?;
        // Compressing takes milliseconds of pure CPU, long enough to stall the
        // other requests on this worker.
        let bytes = tokio::task::spawn_blocking(move || export_zip(&doc, options))
            .await
            .map_err(|e| {
                error!("export panicked: {e}");
                FAILED
            })?
            .map_err(|e| {
                error!("export failed: {e}");
                FAILED
            })?;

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

    #[cfg(test)]
    mod tests {
        use super::*;

        fn addr(host: Option<&str>, port: Option<&str>) -> Result<String, String> {
            let configured = SocketAddr::from(([127, 0, 0, 1], 3000));
            listen_addr(configured, host, port).map(|a| a.to_string())
        }

        #[test]
        fn listen_address_follows_host_and_port() {
            assert_eq!(addr(None, None).unwrap(), "127.0.0.1:3000");
            assert_eq!(addr(None, Some("8080")).unwrap(), "0.0.0.0:8080");
            assert_eq!(
                addr(Some("127.0.0.1"), Some("8080")).unwrap(),
                "127.0.0.1:8080"
            );
            assert_eq!(addr(Some("0.0.0.0"), None).unwrap(), "0.0.0.0:3000");
            assert_eq!(addr(Some("::1"), Some("8080")).unwrap(), "[::1]:8080");
        }

        #[test]
        fn a_typo_never_falls_back_to_every_interface() {
            assert!(addr(Some("127.0.0"), Some("8080")).is_err());
            assert!(addr(None, Some("80800")).is_err());
        }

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
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // The binary only exists in the server build; in the wasm build the entry
    // point is `hydrate()` in lib.rs.
}
