// The editor's view tree nests `View<View<...>>` deep enough to blow the default
// limit of 128 when computing layouts. It only shows up with `--release`: in dev
// rustc never monomorphizes that many layers.
#![recursion_limit = "512"]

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
    use std::error::Error;
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use std::time::Duration;

    use itzamna::server::{
        AppState, AuthMode, BackupConfig, Hosts, ImageLimits, Store, router, serve,
    };
    use leptos::logging::log;
    use leptos::prelude::*;

    /// How long open requests get to finish after a shutdown signal.
    const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);

    pub async fn run() -> Result<(), Box<dyn Error>> {
        let mode = AuthMode::from_vars(&env_var)?;
        let hosts = Hosts::from_vars(&env_var)?;
        let backups = BackupConfig::from_vars(&env_var)?;
        let db_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/page-builder.db".to_string());
        let store = Store::open(&db_url)
            .await
            .map_err(|e| format!("cannot open database {db_url}: {e}"))?;

        let mut options = get_configuration(None)?.leptos_options;
        let (host, port) = (env_var("HOST"), env_var("PORT"));
        options.site_addr = listen_addr(options.site_addr, host.as_deref(), port.as_deref())?;
        let addr = options.site_addr;
        let known_people = matches!(mode, AuthMode::Accounts(_)) || addr.ip().is_loopback();
        let images = ImageLimits::from_vars(&env_var, known_people)?;
        if images.is_none() {
            log!("image uploads are off; IMAGE_UPLOADS=on turns them on");
        }

        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .map_err(|e| format!("cannot listen on {addr}: {e}"))?;
        let app = AppState::new(store.clone(), mode, images, hosts);
        app.start_maintenance(backups);
        log!("{}", app.describe());
        // 0.0.0.0 is where to listen, not an address to open.
        if addr.ip().is_unspecified() {
            log!(
                "listening on {addr}. On this machine, open http://localhost:{}",
                addr.port()
            );
        } else {
            log!("listening on http://{addr}");
        }

        let (stopping, mut stopped) = tokio::sync::watch::channel(());
        let serve = serve(listener, router(options, app), async move {
            shutdown_signal().await;
            log!("shutting down");
            let _ = stopping.send(());
        });
        tokio::select! {
            () = serve => {}
            // One stalled client must not hold the process until systemd kills it.
            () = async {
                let _ = stopped.changed().await;
                tokio::time::sleep(SHUTDOWN_GRACE).await;
            } => log!("some requests did not finish in time"),
        }

        store.close().await;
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
    }
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // The binary only exists in the server build; in the wasm build the entry
    // point is `hydrate()` in lib.rs.
}
