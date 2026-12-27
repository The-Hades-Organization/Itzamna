//! What every request goes through before it reaches the app.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Once};
use std::time::Duration;

use axum::body::{Body, HttpBody};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use futures_util::StreamExt;
use pb_model::{Document, Locale};
use tokio::time::{Instant, timeout, timeout_at};

use super::config::ImageLimits;
use super::limiter::client_address;
use super::memory::{BODIES, GUEST_BODIES, Work, check_parts};
use super::store::{Accounts, Pages, Quota, SESSION_DAYS, User, new_id};
use super::token::{Cookie, Token};
use super::{AccountsMode, AppState};
use crate::api::ApiError;
use crate::api::account::{Account, Viewer};
use crate::api::documents::{OpenDocument, Session, Uploads};

/// Largest accepted request body when pages are shared. A full landing page is
/// some 20 KB of JSON; the slack is for images pasted as `data:` URLs.
const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

/// What a save sends besides the page itself, with room to spare.
const ENVELOPE_BYTES: usize = 4 * 1024;

/// How much of a refused body is still read. A browser that is cut off while
/// sending reports a network failure and never sees the answer.
const DRAIN_BYTES: usize = 8 * 1024 * 1024;

/// How long to wait for the next part of a body, and for all of it.
const STALLED: Duration = Duration::from_secs(20);
const RECEIVING: Duration = Duration::from_secs(3 * 60);

/// How much a body without a declared size grows at a time.
const GROWTH: usize = 64 * 1024;

/// Who sent a request, and therefore which pages it may touch.
///
/// [`identify`] adds it to every request. Handlers have no other way to get
/// [`Pages`].
#[derive(Clone)]
pub struct Access {
    kind: Kind,
    images: Option<ImageLimits>,
    client: String,
    work: Work,
}

#[derive(Clone)]
enum Kind {
    Everybody(Pages),
    Guest,
    SignedIn(Box<SignedIn>),
}

#[derive(Clone)]
struct SignedIn {
    user: User,
    pages: Pages,
    token: Token,
    accounts: Accounts,
    secure: bool,
}

impl Access {
    pub fn pages(&self) -> Result<&Pages, ApiError> {
        match &self.kind {
            Kind::Everybody(pages) => Ok(pages),
            Kind::SignedIn(signed_in) => Ok(&signed_in.pages),
            Kind::Guest => Err(ApiError::SignedOut),
        }
    }

    /// The pages of `account`, which is who the editor was loaded for.
    ///
    /// The cookie is shared by every tab: one of them may have signed in as somebody
    /// else since. Without this, what is on screen in the others would be stored in
    /// the wrong account.
    pub fn pages_of(&self, account: Option<&str>) -> Result<&Pages, ApiError> {
        match (&self.kind, account) {
            (Kind::SignedIn(signed_in), Some(id)) if signed_in.user.id() != id => {
                Err(ApiError::SignedOut)
            }
            _ => self.pages(),
        }
    }

    /// Stores an image for `account`. Without an account nobody can: whoever wants to use
    /// the server to keep files has to say who they are, and has a limit.
    pub async fn add_image(&self, account: Option<&str>, bytes: &[u8]) -> Result<String, ApiError> {
        let pages = self.pages_of(account)?;
        let limits = self.images.as_ref().ok_or(ApiError::ImagesOff)?;
        pages.images().add(bytes, limits).await
    }

    /// Who to count what the server does against: the account, or the address without one.
    pub fn client(&self) -> &str {
        &self.client
    }

    /// The memory this request has for pages.
    pub fn work(&self) -> &Work {
        &self.work
    }

    /// Whether the editor can offer to send images.
    fn uploads(&self) -> Uploads {
        match (&self.images, &self.kind) {
            (None, _) => Uploads::Off,
            (Some(_), Kind::Guest) => Uploads::NeedAccount,
            (Some(limits), _) => Uploads::Allowed {
                max_kb: limits.max_image_kb,
            },
        }
    }

    /// Looks for a page. For a guest none exists, whatever the id.
    pub async fn find(&self, id: &str) -> Result<Option<OpenDocument>, ApiError> {
        match self.pages() {
            Ok(pages) => pages.find(id).await,
            Err(_) => Ok(None),
        }
    }

    /// The page to open the editor with.
    ///
    /// Without pages in the account, or without an account, it is a starter that is
    /// stored nowhere: crawlers and people who only look must not fill the
    /// database.
    pub async fn open_latest(&self, locale: Locale) -> Result<Session, ApiError> {
        let starter = Document::starter_in(locale);
        let (viewer, latest) = match &self.kind {
            Kind::Everybody(pages) => {
                let page = pages.latest_or(&starter).await?;
                (Viewer::Everybody, Some(page))
            }
            Kind::Guest => (Viewer::Guest, None),
            Kind::SignedIn(signed_in) => {
                let account = Account {
                    id: signed_in.user.id().into(),
                    login: signed_in.user.login().into(),
                };
                (Viewer::Account(account), signed_in.pages.latest().await?)
            }
        };
        Ok(Session {
            viewer,
            uploads: self.uploads(),
            saved: latest.is_some(),
            page: latest.unwrap_or_else(|| OpenDocument {
                id: new_id(),
                doc: starter,
                updated_at: String::new(),
            }),
        })
    }

    /// Ends the session, and returns the cookie that makes the browser forget it.
    pub async fn sign_out(&self, everywhere: bool) -> Result<Option<HeaderValue>, ApiError> {
        let Kind::SignedIn(signed_in) = &self.kind else {
            return Ok(None);
        };
        if everywhere {
            signed_in
                .accounts
                .sign_out_everywhere(&signed_in.user)
                .await?;
        } else {
            signed_in.accounts.sign_out(&signed_in.token).await?;
        }
        Ok(Some(Cookie::Session.clear(signed_in.secure)))
    }

    /// Deletes the account if `confirmation` is its login.
    pub async fn delete_account(
        &self,
        confirmation: &str,
    ) -> Result<Option<HeaderValue>, ApiError> {
        let Kind::SignedIn(signed_in) = &self.kind else {
            return Err(ApiError::SignedOut);
        };
        if !confirmation
            .trim()
            .eq_ignore_ascii_case(signed_in.user.login())
        {
            return Err(ApiError::WrongConfirmation);
        }
        signed_in.accounts.delete_account(&signed_in.user).await?;
        Ok(Some(Cookie::Session.clear(signed_in.secure)))
    }
}

/// Decides which pages the request may touch, and renews the session's cookie.
pub async fn identify(State(app): State<AppState>, mut request: Request, next: Next) -> Response {
    let mut renewed = None;
    let address = address_of(&request);
    let kind = match &app.accounts {
        None => Kind::Everybody(app.store.shared_pages()),
        Some(mode) => {
            let secure = mode.auth.is_secure();
            let accounts = app.store.accounts();
            let session = match Cookie::Session.read(request.headers(), secure) {
                None => None,
                Some(token) => match accounts.authenticate(&token).await {
                    Ok(found) => found.map(|(user, extended)| (user, extended, token)),
                    // Not the same as signed out: that would send the person to
                    // sign in again when the problem is here.
                    Err(e) => return refuse(request, e).await,
                },
            };
            match session {
                None => Kind::Guest,
                Some((user, extended, token)) => {
                    if extended {
                        let max_age = SESSION_DAYS * 24 * 60 * 60;
                        renewed = Some(Cookie::Session.set(&token, max_age, secure));
                    }
                    let quota = mode.quota(address);
                    Kind::SignedIn(Box::new(SignedIn {
                        pages: app.store.pages_of(&user, quota),
                        user,
                        token,
                        accounts,
                        secure,
                    }))
                }
            }
        }
    };
    let client = match &kind {
        Kind::SignedIn(signed_in) => signed_in.user.id().to_string(),
        Kind::Everybody(_) | Kind::Guest => address.to_string(),
    };
    let work = Work::new(&client);
    let kind = match kind {
        Kind::Everybody(pages) => Kind::Everybody(pages.counted_in(work.clone())),
        Kind::Guest => Kind::Guest,
        Kind::SignedIn(mut signed_in) => {
            signed_in.pages = signed_in.pages.clone().counted_in(work.clone());
            Kind::SignedIn(signed_in)
        }
    };
    request.extensions_mut().insert(Access {
        kind,
        images: app.images,
        client,
        work: work.clone(),
    });

    let response = next.run(request).await;
    let mut response = work.finish_with(response).await;
    // Signing out sets this cookie too, and has the last word.
    if let Some(cookie) = renewed
        && !response.headers().contains_key(header::SET_COOKIE)
    {
        response.headers_mut().append(header::SET_COOKIE, cookie);
    }
    response
}

impl AccountsMode {
    fn quota(self: &Arc<Self>, address: IpAddr) -> Quota {
        let mode = self.clone();
        Quota {
            max_pages: self.limits.max_pages,
            max_page_bytes: self.limits.max_page_bytes(),
            max_db_bytes: self.limits.max_db_bytes(),
            may_create: Arc::new(move || {
                let taken = mode.new_pages.take(address);
                taken.map_err(|retry_after_secs| ApiError::RateLimited { retry_after_secs })
            }),
        }
    }
}

fn address_of(request: &Request) -> IpAddr {
    let peer = request.extensions().get::<ConnectInfo<SocketAddr>>();
    client_address(peer.map(|info| info.0), request.headers())
}

/// Limits how often an address calls the API, exports or signs in. Only with
/// accounts: on a private server the address limits nothing useful.
pub async fn limit_rate(State(app): State<AppState>, request: Request, next: Next) -> Response {
    if let Some(mode) = &app.accounts {
        let path = request.uri().path();
        let limiter = if path.starts_with("/api/") {
            Some(&mode.requests)
        } else if path.starts_with("/export") {
            Some(&mode.exports)
        } else if path == "/images" && request.method() == Method::POST {
            // Any site can make a browser ask for the address, but not send to it.
            Some(&mode.new_images)
        } else if path.starts_with("/images/") {
            Some(&mode.image_views)
        } else if path.starts_with("/auth/") {
            Some(&mode.sign_ins)
        } else {
            None
        };
        if let Some(Err(retry_after_secs)) = limiter.map(|l| l.take(address_of(&request))) {
            return refuse(request, ApiError::RateLimited { retry_after_secs }).await;
        }
    }
    next.run(request).await
}

/// Refuses bodies larger than a page or an image may be, with an answer the editor can
/// show.
///
/// It comes after [`identify`], because a guest and an account may send different things.
pub async fn limit_body(
    State(app): State<AppState>,
    Extension(access): Extension<Access>,
    request: Request,
    next: Next,
) -> Response {
    let is_image = request.uri().path() == "/images";
    let is_guest = access.pages().is_err();
    let (limit, error) = if is_image {
        let Some(limits) = &app.images else {
            return refuse(request, ApiError::ImagesOff).await;
        };
        if is_guest && request.method() == Method::POST {
            return refuse(request, ApiError::SignedOut).await;
        }
        let limit_kb = limits.max_image_kb;
        (
            limits.max_image_bytes(),
            ApiError::ImageTooLarge { limit_kb },
        )
    } else {
        let limit = match &app.accounts {
            Some(mode) => mode.limits.max_page_bytes(),
            None => MAX_BODY_BYTES - ENVELOPE_BYTES,
        };
        let limit_kb = (limit / 1024) as u32;
        (limit + ENVELOPE_BYTES, ApiError::PageTooLarge { limit_kb })
    };

    let declared = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<usize>().ok());
    if declared.is_some_and(|length| length > limit) {
        return refuse(request, error).await;
    }

    let nothing = request.body().is_end_stream();
    if declared == Some(0) || (declared.is_none() && nothing) {
        return next.run(request).await;
    }

    // Room for all of it at once: bodies with only a part each could wait for each other.
    let budget = if is_guest { &GUEST_BODIES } else { &BODIES };
    let size = declared.unwrap_or(limit);
    let share = match budget.take(access.client(), size).await {
        Ok(share) => share,
        Err(error) => return refuse(request, error).await,
    };
    let deadline = Instant::now() + RECEIVING;
    let (parts, body) = request.into_parts();
    let mut stream = body.into_data_stream();
    let mut bytes = Vec::with_capacity(declared.unwrap_or(0));
    loop {
        let next = timeout_at(deadline.min(Instant::now() + STALLED), stream.next()).await;
        let chunk = match next {
            Ok(Some(Ok(chunk))) => chunk,
            Ok(None) => break,
            Ok(Some(Err(_))) => return StatusCode::BAD_REQUEST.into_response(),
            Err(_) => {
                // The editor tries again by itself after this error.
                let retry_after_secs = 5;
                let error = ApiError::RateLimited { retry_after_secs };
                return (StatusCode::REQUEST_TIMEOUT, Json(error)).into_response();
            }
        };
        if bytes.len() + chunk.len() > limit {
            drop((bytes, share));
            return refuse(Request::from_parts(parts, Body::from_stream(stream)), error).await;
        }
        if bytes.len() + chunk.len() > bytes.capacity() {
            // Doubling could take twice the share.
            bytes.reserve_exact(chunk.len().max(GROWTH));
        }
        bytes.extend_from_slice(&chunk);
    }
    if !is_image {
        if let Err(error) = check_parts(&bytes) {
            return error.into_response();
        }
        match access.work().reserve(&bytes).await {
            Ok(work) => access.work().keep(work),
            Err(error) => return error.into_response(),
        }
    }
    let request = Request::from_parts(parts, Body::from(bytes));
    let response = next.run(request).await;
    drop(share);
    response
}

/// Answers with `error` after reading the body without keeping it.
async fn refuse(request: Request, error: ApiError) -> Response {
    let mut stream = request.into_body().into_data_stream();
    let _ = timeout(RECEIVING, async {
        let mut read = 0;
        while let Ok(Some(Ok(chunk))) = timeout(STALLED, stream.next()).await {
            read += chunk.len();
            if read > DRAIN_BYTES {
                break;
            }
        }
    })
    .await;
    error.into_response()
}

/// Refuses requests to a name that is not one of this server, and says how to add it.
pub async fn known_host(State(app): State<AppState>, request: Request, next: Next) -> Response {
    static LOGGED: Once = Once::new();
    let mut hosts = request.headers().get_all(header::HOST).iter();
    let host = hosts.next().and_then(|host| host.to_str().ok());
    let host = host.unwrap_or_default();
    if hosts.next().is_none() && app.hosts.know(host) {
        return next.run(request).await;
    }
    // Only what a name is made of, because it goes into the answer and the log.
    let name: String = host
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || ".-_:[]".contains(*c))
        .take(100)
        .collect();
    LOGGED.call_once(|| {
        leptos::logging::error!(
            "refused a request to the host {name:?}. If people reach this server by that name, \
             add it to ALLOWED_HOSTS. The next ones are not logged"
        );
    });
    let text = format!(
        "Itzamna does not answer to the name \"{name}\".\n\
         If this server is yours, start it with ALLOWED_HOSTS={name} (several names are \
         separated by commas).\n\n\
         O Itzamna não atende pelo nome \"{name}\".\n\
         Se este servidor é seu, inicie-o com ALLOWED_HOSTS={name} (separe vários nomes com \
         vírgulas).\n\n\
         https://github.com/The-Hades-Organization/Itzamna/blob/main/docs/deploy.md\n"
    );
    (StatusCode::FORBIDDEN, text).into_response()
}

/// Refuses writes that a browser sends on behalf of another site.
///
/// The cookie is `SameSite=Lax`, but that does not cover an editor without
/// cookies on somebody's own machine, which any site they visit can call.
/// Requests that carry neither header do not come from a browser.
pub async fn same_origin(request: Request, next: Next) -> Response {
    let is_read = matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    if is_read || is_same_origin(request.headers()) {
        next.run(request).await
    } else {
        refuse(request, ApiError::CrossSite).await
    }
}

fn is_same_origin(headers: &HeaderMap) -> bool {
    if let Some(site) = headers.get("sec-fetch-site") {
        return site == "same-origin" || site == "none";
    }
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    match (origin.to_str(), headers.get(header::HOST)) {
        (Ok(origin), Some(host)) => origin
            .split_once("://")
            .is_some_and(|(_, origin)| host.as_bytes().eq_ignore_ascii_case(origin.as_bytes())),
        _ => false,
    }
}

/// Adds the headers that limit what other sites, caches and browsers may do with
/// a response.
///
/// There is no `script-src`: hydration runs inline scripts and WebAssembly.
/// The referrer keeps its origin because video players refuse to be embedded by
/// a page that sends none.
pub async fn protect(request: Request, next: Next) -> Response {
    const HEADERS: [(HeaderName, &str); 5] = [
        (
            header::CONTENT_SECURITY_POLICY,
            "frame-ancestors 'none'; base-uri 'none'; object-src 'none'; form-action 'self'",
        ),
        // For browsers that predate `frame-ancestors`.
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "strict-origin-when-cross-origin"),
        (
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ),
    ];
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    for (name, value) in HEADERS {
        headers.insert(name, HeaderValue::from_static(value));
    }
    // Static files choose their own caching. Everything else can hold somebody's
    // pages.
    headers
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(pairs: &[(&'static str, &str)]) -> bool {
        is_same_origin(&HeaderMap::from_iter(
            pairs
                .iter()
                .map(|(k, v)| (HeaderName::from_static(k), v.parse().unwrap())),
        ))
    }

    #[test]
    fn only_the_page_itself_may_write() {
        let host = ("host", "example.org");
        assert!(check(&[host]), "not a browser");
        assert!(check(&[host, ("sec-fetch-site", "same-origin")]));
        assert!(check(&[host, ("origin", "https://example.org")]));
        // Behind a proxy that rewrites `Host`, the browser's own verdict counts.
        assert!(check(&[
            ("host", "127.0.0.1:9030"),
            ("origin", "https://example.org"),
            ("sec-fetch-site", "same-origin"),
        ]));

        assert!(!check(&[host, ("sec-fetch-site", "cross-site")]));
        assert!(!check(&[host, ("sec-fetch-site", "same-site")]));
        assert!(!check(&[host, ("origin", "https://evil.example")]));
        assert!(!check(&[
            host,
            ("origin", "https://example.org.evil.example")
        ]));
        assert!(!check(&[host, ("origin", "null")]));
        assert!(!check(&[("origin", "https://example.org")]));
    }
}
