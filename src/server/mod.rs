//! The HTTP server: routes, access control and storage. Only exists in the server
//! build.

mod assets;
mod auth;
mod config;
#[cfg(feature = "embed-site")]
mod embedded;
mod export;
mod github;
mod guard;
mod image_type;
mod images;
mod limiter;
mod memory;
mod serve;
mod store;
#[cfg(test)]
mod tests;
mod token;

use std::sync::{Arc, LazyLock};
use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::routing::{get, post};
use leptos::logging::{error, log};
use leptos::prelude::*;
use leptos_axum::{AxumRouteListing, LeptosRoutes, generate_route_list, site_pkg_dir_service};

pub use config::{AuthMode, BackupConfig, Hosts, ImageLimits};
pub use guard::Access;
pub use serve::serve;
pub use store::{Pages, Store};

use crate::api::account::SIGN_IN_PATH;
use crate::app::{App, shell};
use auth::{Auth, AuthState};
use config::Limits;
use github::GitHub;
use limiter::Limiter;

// The stand-in for GitHub lets anybody be anybody.
#[cfg(all(feature = "fake-github", not(debug_assertions)))]
compile_error!("the fake-github feature is only for tests and cannot be in a release build");

/// What the requests share.
#[derive(Clone)]
pub struct AppState {
    store: Store,
    /// `None` when everybody shares the same pages.
    accounts: Option<Arc<AccountsMode>>,
    /// `None` when the server takes no images.
    images: Option<ImageLimits>,
    hosts: Arc<Hosts>,
}

struct AccountsMode {
    auth: Arc<Auth>,
    limits: Limits,
    requests: Limiter,
    exports: Limiter,
    sign_ins: Limiter,
    new_pages: Limiter,
    new_images: Limiter,
    image_views: Limiter,
}

impl AccountsMode {
    fn new(auth: Auth, limits: Limits) -> Self {
        const MINUTE: Duration = Duration::from_secs(60);
        Self {
            auth: Arc::new(auth),
            requests: Limiter::new(limits.requests_per_minute, MINUTE),
            exports: Limiter::new(limits.exports_per_minute, MINUTE),
            // Each sign-in takes two requests and makes the server talk to GitHub.
            sign_ins: Limiter::new(20, MINUTE),
            new_pages: Limiter::new(limits.new_pages_per_hour, 60 * MINUTE),
            new_images: Limiter::new(limits.new_images_per_hour, 60 * MINUTE),
            // A page can show many, but the browser keeps them.
            image_views: Limiter::new(1200, MINUTE),
            limits,
        }
    }
}

impl AppState {
    pub fn new(store: Store, mode: AuthMode, images: Option<ImageLimits>, hosts: Hosts) -> Self {
        let accounts = match mode {
            AuthMode::Shared => None,
            AuthMode::Accounts(config) => {
                let github = GitHub::new(
                    config.client_id,
                    config.client_secret,
                    config.public_url.join(auth::CALLBACK_PATH),
                );
                let auth = Auth::new(github, config.public_url.is_https());
                Some(Arc::new(AccountsMode::new(auth, config.limits)))
            }
        };
        Self {
            store,
            accounts,
            images,
            hosts: Arc::new(hosts),
        }
    }

    /// The mode in a few words, for the startup log.
    pub fn describe(&self) -> &'static str {
        match self.accounts {
            Some(_) => "pages belong to accounts, with GitHub sign-in",
            None => "no accounts: whoever reaches the server can change every page",
        }
    }

    /// Forgets expired sessions, deletes images nobody uses and makes backups, now and
    /// every hour.
    pub fn start_maintenance(&self, backups: Option<BackupConfig>) {
        const EVERY: Duration = Duration::from_secs(60 * 60);
        let app = self.clone();
        tokio::spawn(async move {
            let mut timer = tokio::time::interval(EVERY);
            loop {
                timer.tick().await;
                if app.accounts.is_some()
                    && let Err(e) = app.store.accounts().remove_expired_sessions().await
                {
                    error!("could not delete expired sessions: {e}");
                }
                match app.store.remove_unused_images().await {
                    Ok(0) => {}
                    Ok(removed) => log!("deleted {removed} images that no page uses"),
                    Err(e) => error!("could not delete unused images: {e}"),
                }
                if let Some(config) = &backups {
                    match app.store.back_up_if_due(config).await {
                        Ok(None) => {}
                        Ok(Some(file)) => log!("backup written to {}", file.display()),
                        Err(e) => error!("BACKUP FAILED: {e}"),
                    }
                }
            }
        });
    }
}

/// The pages of the app, listed once in each process.
///
/// Data that starts to load while Leptos makes the list, for any page of the process, never
/// arrives. So nothing may list the routes again while the server takes requests, or while
/// a test renders with a server of its own.
static ROUTES: LazyLock<Vec<AxumRouteListing>> = LazyLock::new(|| generate_route_list(App));

pub fn router(options: LeptosOptions, app: AppState) -> Router {
    let routes = ROUTES.clone();
    // The Leptos fallback also serves these files, but it drops the request
    // headers, so it can never answer 304 and every visit downloads the whole
    // wasm again.
    let pkg = Router::new()
        .fallback_service(site_pkg_dir_service(&options))
        .layer(from_fn(assets::revalidate));

    let auth = match &app.accounts {
        None => Router::new(),
        Some(mode) => Router::new()
            .route(SIGN_IN_PATH, get(auth::login))
            .route(auth::CALLBACK_PATH, get(auth::callback))
            .with_state(AuthState {
                auth: mode.auth.clone(),
                accounts: app.store.accounts(),
            }),
    };

    // The last layer is the first to see a request.
    let router = Router::new()
        .route("/export", post(export::sent))
        .route("/export/{file}", get(export::stored))
        .route("/images", post(images::upload))
        .route("/images/{file}", get(images::show))
        .leptos_routes(&options, routes, {
            let options = options.clone();
            move || shell(options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(shell))
        // `limit_body` limits it, with an answer the editor understands.
        .layer(DefaultBodyLimit::disable())
        .layer(from_fn_with_state(app.clone(), guard::limit_body))
        .layer(from_fn_with_state(app.clone(), guard::identify))
        // Neither needs to know who is asking, nor reads a body.
        .route_service(
            &format!("/{}/{{*file}}", options.site_pkg_dir.trim_matches('/')),
            pkg,
        )
        .merge(auth)
        .layer(from_fn_with_state(app.clone(), guard::limit_rate))
        .layer(from_fn(guard::same_origin))
        .layer(from_fn_with_state(app, guard::known_host))
        .with_state(options);
    #[cfg(feature = "embed-site")]
    let router = router.layer(from_fn(embedded::serve));
    router.layer(from_fn(guard::protect))
}
