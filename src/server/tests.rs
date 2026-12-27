//! The real routes, from the cookie to the database, against a stand-in for GitHub.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use axum::body::Body;
use axum::extract::{ConnectInfo, Form};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use leptos::config::LeptosOptions;
use leptos::server_fn::ServerFn;
use pb_model::{BlockKind, BlockProps, Document, Locale};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tower::ServiceExt;

use super::auth::{Auth, CALLBACK_PATH};
use super::config::{ImageLimits, Limits};
use super::github::{GitHub, base64url};
use super::image_type::samples;
use super::{AccountsMode, AppState, Store, router};
use crate::api::ApiError;
use crate::api::account::{DeleteAccount, SIGN_IN_PATH, SignOut, Viewer};
use crate::api::documents::*;

const ORIGIN: &str = "http://127.0.0.1:3000";

/// Answers like GitHub does. The code says who is signing in and carries the PKCE
/// challenge, so that a wrong verifier is noticed.
async fn fake_github() -> String {
    async fn token(Form(form): Form<HashMap<String, String>>) -> Response {
        assert_eq!(form["client_id"], "client");
        assert_eq!(form["client_secret"], "shh");
        assert_eq!(form["redirect_uri"], format!("{ORIGIN}{CALLBACK_PATH}"));
        let (who, challenge) = form["code"].split_once('.').unwrap();
        match who {
            "down" => return StatusCode::BAD_GATEWAY.into_response(),
            "limited" => return StatusCode::TOO_MANY_REQUESTS.into_response(),
            "nonsense" => return "<html>".into_response(),
            "slow" => tokio::time::sleep(Duration::from_secs(60)).await,
            _ => {}
        }
        let verifier = Sha256::digest(form["code_verifier"].as_bytes());
        if who == "expired" || base64url(&verifier) != challenge {
            return Json(json!({ "error": "bad_verification_code" })).into_response();
        }
        Json(json!({ "access_token": who, "scope": "", "token_type": "bearer" })).into_response()
    }
    async fn user(headers: HeaderMap) -> Json<Value> {
        assert!(headers.contains_key(header::USER_AGENT));
        let token = headers[header::AUTHORIZATION].to_str().unwrap();
        let id: u64 = token.strip_prefix("Bearer ").unwrap().parse().unwrap();
        Json(json!({ "id": id, "login": format!("user-{id}"), "email": null }))
    }
    let app = Router::new()
        .route("/login/oauth/access_token", post(token))
        .route("/user", get(user));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    url
}

struct Server {
    router: Router,
    store: Store,
    _dir: tempfile::TempDir,
}

async fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("sqlite://{}", dir.path().join("test.db").display());
    (dir, Store::open(&url).await.unwrap())
}

fn options() -> LeptosOptions {
    LeptosOptions::builder().output_name("itzamna").build()
}

async fn accounts_server(limits: Limits) -> Server {
    server_with_images(limits, Some(ImageLimits::default())).await
}

async fn server_with_images(limits: Limits, images: Option<ImageLimits>) -> Server {
    let (dir, store) = store().await;
    let github = GitHub::fake(&fake_github().await, format!("{ORIGIN}{CALLBACK_PATH}"));
    let app = AppState {
        store: store.clone(),
        accounts: Some(Arc::new(AccountsMode::new(
            Auth::new(github, false),
            limits,
        ))),
        images,
        hosts: Arc::default(),
    };
    Server {
        router: router(options(), app),
        store,
        _dir: dir,
    }
}

async fn shared_server() -> Server {
    let (dir, store) = store().await;
    let app = AppState {
        store: store.clone(),
        accounts: None,
        images: Some(ImageLimits::default()),
        hosts: Arc::default(),
    };
    Server {
        router: router(options(), app),
        store,
        _dir: dir,
    }
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Reply {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    fn json<T: serde::de::DeserializeOwned>(&self) -> T {
        serde_json::from_slice(&self.body).unwrap_or_else(|e| panic!("{e}: {}", self.text()))
    }

    fn header(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", |v| v.to_str().unwrap())
    }

    /// Asserts that it failed with `error` and the status that goes with it.
    fn assert_error(&self, error: ApiError) {
        assert_eq!(self.json::<ApiError>(), error);
        assert_eq!(self.status, error.status());
    }
}

/// A browser: remembers cookies and comes from one address.
#[derive(Clone)]
struct Browser {
    router: Router,
    cookies: HashMap<String, String>,
    address: String,
}

impl Server {
    fn browser(&self) -> Browser {
        Browser {
            router: self.router.clone(),
            cookies: HashMap::new(),
            address: "203.0.113.1".into(),
        }
    }

    async fn signed_in(&self, who: u64) -> Browser {
        let mut browser = self.browser();
        browser.address = format!("203.0.113.{who}");
        browser.sign_in(&who.to_string()).await;
        browser
    }

    async fn rows(&self) -> usize {
        self.store.count_everything().await
    }
}

impl Browser {
    async fn send(&mut self, mut request: Request<Body>) -> Reply {
        let peer: SocketAddr = "127.0.0.1:50000".parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let headers = request.headers_mut();
        headers.insert("host", "127.0.0.1:3000".parse().unwrap());
        if !headers.contains_key("x-forwarded-for") {
            headers.insert("x-forwarded-for", self.address.parse().unwrap());
        }
        let cookies: Vec<_> = self
            .cookies
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        if !cookies.is_empty() {
            headers.insert(header::COOKIE, cookies.join("; ").parse().unwrap());
        }

        let response = self.router.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        for cookie in parts.headers.get_all(header::SET_COOKIE) {
            let cookie = cookie.to_str().unwrap();
            assert!(
                cookie.contains("; HttpOnly; SameSite=Lax"),
                "readable by scripts: {cookie}"
            );
            let (name, value) = cookie.split(';').next().unwrap().split_once('=').unwrap();
            if cookie.contains("Max-Age=0;") {
                self.cookies.remove(name);
            } else {
                self.cookies.insert(name.into(), value.into());
            }
        }
        Reply {
            status: parts.status,
            headers: parts.headers,
            body: axum::body::to_bytes(body, usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        }
    }

    async fn get(&mut self, path: &str) -> Reply {
        let request = Request::get(path).body(Body::empty()).unwrap();
        self.send(request).await
    }

    async fn post(&mut self, path: &str, content_type: &str, body: String) -> Reply {
        let request = Request::post(path)
            .header(header::CONTENT_TYPE, content_type)
            .header("sec-fetch-site", "same-origin")
            .body(Body::from(body))
            .unwrap();
        self.send(request).await
    }

    async fn form(&mut self, path: &str, body: &str) -> Reply {
        self.post(path, "application/x-www-form-urlencoded", body.into())
            .await
    }

    async fn json(&mut self, path: &str, body: Value) -> Reply {
        self.post(path, "application/json", body.to_string()).await
    }

    /// Goes to GitHub, and returns the address it would send the browser back to.
    async fn go_to_github(&mut self, who: &str) -> String {
        let reply = self.get(SIGN_IN_PATH).await;
        assert_eq!(reply.status, StatusCode::SEE_OTHER);
        let location = reply.header("location");
        let param = |name: &str| {
            let (_, rest) = location.split_once(&format!("{name}=")).unwrap();
            rest.split('&').next().unwrap()
        };
        let (state, challenge) = (param("state"), param("code_challenge"));
        assert_eq!(param("code_challenge_method"), "S256");
        format!("{CALLBACK_PATH}?code={who}.{challenge}&state={state}")
    }

    async fn sign_in(&mut self, who: &str) {
        let back = self.go_to_github(who).await;
        let reply = self.get(&back).await;
        assert_eq!(reply.header("location"), "/", "{who}");
    }

    async fn list(&mut self) -> Vec<DocumentSummary> {
        self.form(ListDocuments::PATH, "").await.json()
    }

    async fn names(&mut self) -> Vec<String> {
        self.list().await.into_iter().map(|d| d.name).collect()
    }

    async fn load(&mut self, id: &str) -> Reply {
        self.form(LoadDocument::PATH, &format!("id={id}")).await
    }

    async fn save(&mut self, id: &str, doc: &Document) -> Reply {
        self.json(SaveDocument::PATH, json!({ "id": id, "doc": doc }))
            .await
    }

    async fn save_new(&mut self, draft: &str, doc: &Document) -> Reply {
        self.json(SaveNewDocument::PATH, json!({ "draft": draft, "doc": doc }))
            .await
    }

    async fn create(&mut self, name: &str) -> Reply {
        self.form(CreateDocument::PATH, &format!("name={name}&locale=en"))
            .await
    }

    async fn delete(&mut self, id: &str) -> Reply {
        self.form(DeleteDocument::PATH, &format!("id={id}")).await
    }

    async fn upload(&mut self, bytes: Vec<u8>) -> Reply {
        let request = Request::post("/images")
            // Whatever the browser says about the file does not matter.
            .header(header::CONTENT_TYPE, "text/html")
            .header("sec-fetch-site", "same-origin")
            .body(Body::from(bytes))
            .unwrap();
        self.send(request).await
    }

    async fn open(&mut self) -> Session {
        self.form(OpenLatest::PATH, "locale=en").await.json()
    }
}

fn page(name: &str) -> Document {
    let mut doc = Document::starter_in(Locale::En);
    doc.name = name.into();
    doc
}

/// How long a test that renders may take. They take seconds.
const RENDERING_LIMIT: Duration = Duration::from_secs(120);

/// Runs a test that renders the editor. Unoptimized, its nested views need more
/// stack than the 2 MB of a test thread.
///
/// One that hangs fails with its name instead of holding the whole run. Its thread stays
/// behind, since nothing can stop it.
fn rendering(test: impl Future<Output = ()> + Send + 'static) {
    let (finished, wait) = std::sync::mpsc::channel::<()>();
    let run = move || {
        // Dropped when this ends, even by a panic.
        let _finished = finished;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(test);
    };
    let thread = std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(run)
        .unwrap();
    if wait.recv_timeout(RENDERING_LIMIT) == Err(RecvTimeoutError::Timeout) {
        panic!("still running after {RENDERING_LIMIT:?}");
    }
    if let Err(panic) = thread.join() {
        std::panic::resume_unwind(panic);
    }
}

const DRAFT: &str = "6f9619ff-8b86-4d01-b42d-00cf4fc964ff";

#[tokio::test]
async fn one_account_cannot_touch_the_pages_of_another() {
    let server = accounts_server(Limits::default()).await;
    let mut ana = server.signed_in(1).await;
    let mut bia = server.signed_in(2).await;
    let secret: OpenDocument = ana.create("secret").await.json();
    let id = secret.id.as_str();

    let missing = "00000000-0000-4000-8000-000000000000";
    let mut guest = server.browser();
    for id in [id, missing] {
        bia.load(id).await.assert_error(ApiError::NotFound);
        bia.save(id, &page("stolen"))
            .await
            .assert_error(ApiError::NotFound);
        bia.delete(id).await.assert_error(ApiError::NotFound);
        bia.get(&format!("/export/{id}.zip"))
            .await
            .assert_error(ApiError::NotFound);

        guest.load(id).await.assert_error(ApiError::NotFound);
        guest
            .get(&format!("/export/{id}.zip"))
            .await
            .assert_error(ApiError::NotFound);
        guest
            .save(id, &page("stolen"))
            .await
            .assert_error(ApiError::SignedOut);
        guest.delete(id).await.assert_error(ApiError::SignedOut);
    }
    assert!(bia.list().await.is_empty() && guest.list().await.is_empty());
    assert!(!bia.open().await.saved && !guest.open().await.saved);
    guest.create("x").await.assert_error(ApiError::SignedOut);
    guest
        .save_new(DRAFT, &page("x"))
        .await
        .assert_error(ApiError::SignedOut);

    // Proposing the id of somebody else's page makes a page of one's own.
    let own: Saved = bia.save_new(id, &page("mine")).await.json();
    assert_ne!(own.id, id);
    let recover = json!({ "id": id, "base": secret.updated_at, "doc": page("also mine") });
    let own: Saved = bia.json(RecoverDocument::PATH, recover).await.json();
    assert_ne!(own.id, id);

    assert_eq!(ana.names().await, ["secret"]);
    assert_eq!(ana.load(id).await.json::<OpenDocument>().doc, secret.doc);
    let zip = ana.get(&format!("/export/{id}.zip?hosting=1")).await;
    assert_eq!(zip.header("content-type"), "application/zip");
    assert!(zip.body.starts_with(b"PK"));
}

#[tokio::test]
async fn the_same_account_has_the_same_pages_in_every_browser() {
    let server = accounts_server(Limits::default()).await;
    let mut laptop = server.signed_in(1).await;
    let created: OpenDocument = laptop.create("mine").await.json();

    let mut phone = server.signed_in(1).await;
    assert_eq!(phone.names().await, ["mine"]);
    let renamed = phone.save(&created.id, &page("from the phone")).await;
    assert_eq!(renamed.status, StatusCode::OK);
    assert_eq!(laptop.names().await, ["from the phone"]);

    // Losing the cookies loses nothing.
    laptop.cookies.clear();
    assert!(laptop.names().await.is_empty());
    laptop.sign_in("1").await;
    assert_eq!(laptop.names().await, ["from the phone"]);
}

#[tokio::test]
async fn a_tab_left_open_does_not_save_into_the_next_account() {
    let server = accounts_server(Limits::default()).await;
    let mut browser = server.signed_in(1).await;
    let page_of_ana: OpenDocument = browser.create("ana").await.json();
    let Viewer::Account(ana) = browser.open().await.viewer else {
        panic!("not signed in");
    };
    // Another tab signs in as somebody else, and both share the cookie.
    browser.sign_in("2").await;
    let doc = page("typed by ana");
    for (path, body) in [
        (
            SaveDocument::PATH,
            json!({ "id": page_of_ana.id, "doc": doc, "account": ana.id }),
        ),
        (
            SaveNewDocument::PATH,
            json!({ "draft": DRAFT, "doc": doc, "account": ana.id }),
        ),
        (
            RecoverDocument::PATH,
            json!({ "id": DRAFT, "doc": doc, "account": ana.id }),
        ),
    ] {
        browser
            .json(path, body)
            .await
            .assert_error(ApiError::SignedOut);
    }
    let body = format!("id={}&account={}", page_of_ana.id, ana.id);
    let reply = browser.form(DeleteDocument::PATH, &body).await;
    reply.assert_error(ApiError::SignedOut);
    assert!(browser.list().await.is_empty());
}

#[tokio::test]
async fn signing_out_ends_the_session_on_the_server() {
    let server = accounts_server(Limits::default()).await;
    let mut laptop = server.signed_in(1).await;
    laptop.create("mine").await;
    let mut phone = server.signed_in(1).await;
    let mut stolen = laptop.clone();

    let reply = laptop.form(SignOut::PATH, "everywhere=false").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(laptop.cookies.is_empty());
    stolen.create("x").await.assert_error(ApiError::SignedOut);
    assert_eq!(phone.names().await, ["mine"]);

    laptop.sign_in("1").await;
    phone.form(SignOut::PATH, "everywhere=true").await;
    laptop.create("x").await.assert_error(ApiError::SignedOut);

    // Every sign-in gives a new token and retires the one before.
    laptop.sign_in("1").await;
    let mut before = laptop.clone();
    laptop.sign_in("1").await;
    assert_ne!(before.cookies, laptop.cookies);
    before.create("x").await.assert_error(ApiError::SignedOut);
    assert_eq!(laptop.names().await, ["mine"]);
}

#[tokio::test]
async fn deleting_an_account_needs_its_name() {
    let server = accounts_server(Limits::default()).await;
    let mut ana = server.signed_in(1).await;
    ana.create("mine").await;
    ana.form(DeleteAccount::PATH, "confirmation=user-2")
        .await
        .assert_error(ApiError::WrongConfirmation);
    assert_eq!(ana.names().await, ["mine"]);

    let reply = ana.form(DeleteAccount::PATH, "confirmation=user-1").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(ana.cookies.is_empty());
    assert_eq!(server.rows().await, 0);

    server
        .browser()
        .form(DeleteAccount::PATH, "confirmation=user-1")
        .await
        .assert_error(ApiError::SignedOut);
}

#[test]
fn looking_writes_nothing() {
    rendering(async {
        let server = accounts_server(Limits::default()).await;
        let mut guest = server.browser();
        for _ in 0..3 {
            let home = guest.get("/").await;
            assert_eq!(home.status, StatusCode::OK);
            assert!(home.text().contains("data-pb-block"), "no starter page");
            assert!(guest.cookies.is_empty(), "a visit needs no cookie");
        }
        guest.open().await;
        assert_eq!(server.rows().await, 0);

        // Signing in creates the account, but no page until the first edit.
        let mut ana = server.signed_in(1).await;
        let rows = server.rows().await;
        let first = ana.open().await;
        ana.get("/").await;
        assert!(!first.saved);
        assert_eq!(server.rows().await, rows);

        // A first save sent twice, because the answer to one was lost.
        let a: Saved = ana.save_new(&first.page.id, &page("one")).await.json();
        let b: Saved = ana.save_new(&first.page.id, &page("two")).await.json();
        assert_eq!(a.id, b.id);
        assert_eq!(ana.names().await, ["two"]);
        assert_eq!(ana.open().await.page.id, a.id);
    });
}

#[tokio::test]
async fn a_draft_made_before_signing_in_goes_to_the_account_once() {
    let server = accounts_server(Limits::default()).await;
    let mut ana = server.signed_in(1).await;
    let draft = json!({ "id": DRAFT, "base": null, "doc": page("draft") });
    let first: Saved = ana.json(RecoverDocument::PATH, draft.clone()).await.json();
    let again: Saved = ana.json(RecoverDocument::PATH, draft).await.json();
    assert_eq!(first, again);
    assert_eq!(ana.names().await, ["draft"]);
}

#[tokio::test]
async fn a_guest_can_export_what_is_on_screen() {
    let server = accounts_server(Limits::default()).await;
    let mut guest = server.browser();
    let doc = serde_json::to_value(page("My Page")).unwrap();
    let zip = guest.json("/export?hosting=0", doc).await;
    assert_eq!(zip.status, StatusCode::OK);
    assert!(zip.body.starts_with(b"PK"));
    assert!(
        zip.header("content-disposition")
            .contains("\"my-page.zip\"")
    );
    assert_eq!(server.rows().await, 0);
}

#[tokio::test]
async fn a_page_of_a_newer_format_says_so() {
    let server = shared_server().await;
    let mut browser = server.browser();
    let id = browser.open().await.page.id;
    let mut doc = serde_json::to_value(page("from the future")).unwrap();
    doc["format"] = 99.into();
    browser
        .json("/export", doc.clone())
        .await
        .assert_error(ApiError::NewerFormat);
    let reply = browser
        .json(SaveDocument::PATH, json!({ "id": id, "doc": doc }))
        .await;
    assert_eq!(reply.json::<ApiError>(), ApiError::NewerFormat);

    // A tab that release 0.1.0 opened sends pages without a format.
    doc.as_object_mut().unwrap().remove("format");
    let reply = browser
        .json(SaveDocument::PATH, json!({ "id": id, "doc": doc }))
        .await;
    assert_eq!(reply.status, StatusCode::OK);
    let reply = browser.json("/export", json!({ "name": "x" })).await;
    reply.assert_error(ApiError::InvalidPage);
}

/* ---------------------------------- sign-in --------------------------------- */

#[tokio::test]
async fn a_sign_in_works_once_and_only_where_it_started() {
    let server = accounts_server(Limits::default()).await;
    const EXPIRED: &str = "/?sign_in=expired";

    // Sent to somebody else, who would end up in an account that is not theirs.
    let mut attacker = server.browser();
    let back = attacker.go_to_github("1").await;
    let mut victim = server.browser();
    assert_eq!(victim.get(&back).await.header("location"), EXPIRED);
    victim.go_to_github("2").await;
    assert_eq!(victim.get(&back).await.header("location"), EXPIRED);
    assert!(!victim.cookies.contains_key("itzamna_session"));

    // Replayed, with the cookie it had.
    let before = attacker.clone();
    assert_eq!(attacker.get(&back).await.header("location"), "/");
    let mut replay = before;
    assert_eq!(replay.get(&back).await.header("location"), EXPIRED);
    assert!(!replay.cookies.contains_key("itzamna_session"));

    // The verifier never leaves the server.
    let mut browser = server.browser();
    let reply = browser.get(SIGN_IN_PATH).await;
    assert!(!format!("{:?}", reply.headers).contains("verifier"));
    assert_eq!(browser.cookies.len(), 1);

    for bad in [
        "",
        "?code=1.x",
        "?code=1.x&state=zz",
        "?error=access_denied",
    ] {
        let reply = browser.get(&format!("{CALLBACK_PATH}{bad}")).await;
        assert_eq!(reply.header("location"), EXPIRED, "{bad}");
    }
}

#[test]
fn a_failed_sign_in_says_why_and_leaves_sessions_alone() {
    rendering(async {
        let server = accounts_server(Limits::default()).await;
        let mut ana = server.signed_in(1).await;
        ana.create("mine").await;
        for (who, problem) in [
            ("expired", "expired"),
            ("down", "unavailable"),
            ("limited", "unavailable"),
            ("nonsense", "unavailable"),
            ("slow", "unavailable"),
        ] {
            let back = ana.go_to_github(who).await;
            let reply = ana.get(&back).await;
            assert_eq!(
                reply.header("location"),
                format!("/?sign_in={problem}"),
                "{who}"
            );
            // The session from before works with GitHub out of reach.
            assert_eq!(ana.names().await, ["mine"], "{who}");
        }

        let back = ana.go_to_github("1").await;
        let (_, state) = back.split_once("state=").unwrap();
        let cancelled = format!("{CALLBACK_PATH}?error=access_denied&state={state}");
        let reply = ana.get(&cancelled).await;
        assert_eq!(reply.header("location"), "/?sign_in=cancelled");

        let home = ana.get("/?sign_in=cancelled").await.text();
        assert!(home.contains("You cancelled the sign-in"));
        let home = ana.get("/?sign_in=%3Cscript%3E").await.text();
        assert!(!home.contains("page-error"));
    });
}

/* ---------------------------------- limits ---------------------------------- */

#[tokio::test]
async fn limits_answer_with_their_own_status() {
    let limits = Limits {
        max_pages: 2,
        max_page_kb: 64,
        ..Limits::default()
    };
    let server = accounts_server(limits).await;
    let mut ana = server.signed_in(1).await;
    let one: OpenDocument = ana.create("one").await.json();
    ana.create("two").await;
    let third = ana.create("three").await;
    third.assert_error(ApiError::TooManyPages { limit: 2 });
    assert_eq!(third.status, StatusCode::FORBIDDEN);

    // Refused by its size on arrival, and after parsing.
    for size in [66, 1000] {
        let big = page(&"x".repeat(size * 1024));
        let reply = ana.save(&one.id, &big).await;
        reply.assert_error(ApiError::PageTooLarge { limit_kb: 64 });
        assert_eq!(reply.status, StatusCode::PAYLOAD_TOO_LARGE);
    }
    assert_eq!(ana.load(&one.id).await.json::<OpenDocument>().doc, one.doc);
}

#[tokio::test]
async fn the_largest_page_can_be_saved_opened_and_exported() {
    let server = accounts_server(Limits::default()).await;
    let mut ana = server.signed_in(1).await;
    let one: OpenDocument = ana.create("one").await.json();
    let mut large = page("large");
    let mut props = BlockKind::Checklist.default_props();
    let BlockProps::Checklist(list) = &mut props else {
        panic!("not a checklist");
    };
    list.items = vec!["x".into(); 11_000];
    large.push(props);

    // None may wait for what it holds itself.
    for _ in 0..2 {
        let saved = ana.save(&one.id, &large).await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.text());
        let opened = ana.load(&one.id).await;
        assert_eq!(opened.status, StatusCode::OK, "{}", opened.text());
        assert_eq!(opened.json::<OpenDocument>().doc, large);
        let exported = ana.get(&format!("/export/{}.zip", one.id)).await;
        assert_eq!(exported.status, StatusCode::OK);
    }

    // Nor for what the others hold.
    let mut tabs = Vec::new();
    for who in [1, 1, 1, 1, 1, 1, 2, 3] {
        tabs.push(server.signed_in(who).await);
    }
    let answers = tabs.iter_mut().map(|tab| tab.load(&one.id));
    let answers = futures_util::future::join_all(answers).await;
    let answers: Vec<u16> = answers.iter().map(|a| a.status.as_u16()).collect();
    assert_eq!(answers, [200, 200, 200, 200, 200, 200, 404, 404]);
}

#[tokio::test]
async fn a_full_server_says_so() {
    let limits = Limits {
        max_db_mb: 0,
        ..Limits::default()
    };
    let server = accounts_server(limits).await;
    let mut ana = server.signed_in(1).await;
    let reply = ana.create("one").await;
    reply.assert_error(ApiError::StorageFull);
    assert_eq!(reply.status, StatusCode::INSUFFICIENT_STORAGE);
}

#[test]
fn each_address_has_its_own_rate_and_cannot_forge_another() {
    rendering(async {
        let limits = Limits {
            requests_per_minute: 3,
            exports_per_minute: 1,
            ..Limits::default()
        };
        let server = accounts_server(limits).await;
        let mut guest = server.browser();
        for _ in 0..3 {
            assert!(guest.list().await.is_empty());
        }
        let refused = guest.form(ListDocuments::PATH, "").await;
        assert_eq!(refused.status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(refused.header("retry-after"), "20");

        // The proxy appends the real address to whatever the client sent.
        let forged = Request::post(ListDocuments::PATH)
            .header("x-forwarded-for", "198.51.100.9, 203.0.113.1")
            .body(Body::empty())
            .unwrap();
        let reply = guest.send(forged).await;
        assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);

        let doc = serde_json::to_value(page("x")).unwrap();
        assert_eq!(
            guest.json("/export", doc.clone()).await.status,
            StatusCode::OK
        );
        let refused = guest.json("/export", doc).await;
        assert_eq!(refused.status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            guest.get("/").await.status,
            StatusCode::OK,
            "looking is free"
        );

        let mut other = server.browser();
        other.address = "203.0.113.2".into();
        assert!(other.list().await.is_empty());
    });
}

#[tokio::test]
async fn new_pages_have_a_rate_of_their_own() {
    let limits = Limits {
        new_pages_per_hour: 1,
        ..Limits::default()
    };
    let server = accounts_server(limits).await;
    let mut ana = server.signed_in(1).await;
    let one: OpenDocument = ana.create("one").await.json();
    let refused = ana.create("two").await;
    assert_eq!(refused.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        ana.save(&one.id, &page("edited")).await.status,
        StatusCode::OK
    );
}

/* ---------------------------------- images ---------------------------------- */

/// A page whose only image is at `url`.
fn page_with_image(url: &str) -> Document {
    let mut doc = page("with image");
    let hero = doc.blocks[1].id;
    let pb_model::BlockProps::Hero(props) = &mut doc.get_mut(hero).unwrap().props else {
        panic!("not a hero");
    };
    props.image_url = Some(url.into());
    doc
}

fn contains(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

#[tokio::test]
async fn an_image_belongs_to_the_account_that_sent_it() {
    let server = accounts_server(Limits::default()).await;
    let mut ana = server.signed_in(1).await;
    let mut bia = server.signed_in(2).await;
    let mut guest = server.browser();
    let image = samples::png(3, 5);

    let url: String = ana.upload(image.clone()).await.json();
    let shown = ana.get(&url).await;
    assert_eq!(shown.body, image);
    assert_eq!(shown.header("content-type"), "image/png");
    assert_eq!(shown.header("x-content-type-options"), "nosniff");
    assert_eq!(shown.header("cross-origin-resource-policy"), "same-origin");
    assert!(shown.header("cache-control").starts_with("private"));
    assert_eq!(ana.upload(image.clone()).await.json::<String>(), url);

    // One that is read in several pieces.
    let mut long = samples::png(5, 5);
    long.extend((0..400_000u32).map(|n| (n % 251) as u8));
    let address: String = ana.upload(long.clone()).await.json();
    let shown = ana.get(&address).await;
    assert_eq!(shown.header("content-length"), long.len().to_string());
    assert!(shown.body == long, "the pieces do not add up");

    // The same bytes from another account do not reveal that they are already here.
    let own: String = bia.upload(image.clone()).await.json();
    assert_ne!(own, url);
    for other in [&mut bia, &mut guest] {
        other.get(&url).await.assert_error(ApiError::NotFound);
        let doc = serde_json::to_value(page_with_image(&url)).unwrap();
        let zip = other.json("/export", doc).await;
        assert_eq!(zip.status, StatusCode::OK);
        assert!(!contains(&zip.body, &image), "exported somebody else's");
    }
    for wrong in [url.replace(".png", ".gif"), url.replace(".png", "")] {
        ana.get(&wrong).await.assert_error(ApiError::NotFound);
    }

    // Without an account nothing is stored.
    let rows = server.rows().await;
    let refused = guest.upload(samples::gif(1, 1)).await;
    refused.assert_error(ApiError::SignedOut);
    assert_eq!(server.rows().await, rows);
    assert_eq!(guest.open().await.uploads, Uploads::NeedAccount);
    assert_eq!(ana.open().await.uploads, Uploads::Allowed { max_kb: 2048 });

    // A tab opened for another account does not send into this one.
    let request = Request::post("/images?account=somebody-else")
        .body(Body::from(samples::gif(1, 1)))
        .unwrap();
    ana.send(request).await.assert_error(ApiError::SignedOut);
}

#[tokio::test]
async fn an_image_cannot_be_linked_to_or_shown_elsewhere() {
    for server in [
        accounts_server(Limits::default()).await,
        shared_server().await,
    ] {
        let mut browser = server.browser();
        if browser.open().await.uploads == Uploads::NeedAccount {
            browser.sign_in("1").await;
        }
        let url: String = browser.upload(samples::jpeg(3, 5)).await.json();
        for (site, dest, allowed) in [
            ("same-origin", "image", true),
            ("same-origin", "document", false),
            ("same-origin", "iframe", false),
            ("cross-site", "image", false),
            ("cross-site", "document", false),
            ("same-site", "image", false),
            ("none", "document", false),
        ] {
            let request = Request::get(&url)
                .header("sec-fetch-site", site)
                .header("sec-fetch-dest", dest)
                .body(Body::empty())
                .unwrap();
            let reply = browser.send(request).await;
            assert_eq!(reply.status.is_success(), allowed, "{site} {dest}");
        }
        for (name, value) in [
            ("sec-fetch-site", "cross-site"),
            ("origin", "https://evil.example"),
        ] {
            let request = Request::post("/images")
                .header(name, value)
                .body(Body::from(samples::gif(1, 1)))
                .unwrap();
            let reply = browser.send(request).await;
            reply.assert_error(ApiError::CrossSite);
        }
    }
}

#[tokio::test]
async fn images_have_limits_and_a_rate() {
    let limits = Limits {
        new_images_per_hour: 5,
        max_page_kb: 1,
        ..Limits::default()
    };
    let images = ImageLimits {
        max_image_kb: 8,
        max_images: 1,
        ..ImageLimits::default()
    };
    let server = server_with_images(limits.clone(), Some(images)).await;
    let mut ana = server.signed_in(1).await;
    // What another site can make a browser ask for does not count.
    for _ in 0..10 {
        let reply = ana.get("/images").await;
        assert_eq!(reply.status, StatusCode::METHOD_NOT_ALLOWED);
    }
    let mut big = samples::png(3, 5);
    big.resize(8 * 1024, 0);
    let first = ana.upload(big.clone()).await;
    assert_eq!(first.status, StatusCode::OK, "larger than a page may be");
    big.push(0);
    let error = ApiError::ImageTooLarge { limit_kb: 8 };
    ana.upload(big).await.assert_error(error);
    let svg = b"<svg xmlns='http://www.w3.org/2000/svg' onload='alert(1)'/>";
    let reply = ana.upload(svg.to_vec()).await;
    reply.assert_error(ApiError::NotAnImage);
    let second = ana.upload(samples::gif(1, 1)).await;
    second.assert_error(ApiError::TooManyImages { limit: 1 });
    ana.upload(vec![]).await.assert_error(ApiError::NotAnImage);
    let sixth = ana.upload(vec![]).await;
    assert_eq!(sixth.status, StatusCode::TOO_MANY_REQUESTS);

    let off = server_with_images(limits, None).await;
    let mut ana = off.signed_in(1).await;
    assert_eq!(ana.open().await.uploads, Uploads::Off);
    let reply = ana.upload(samples::gif(1, 1)).await;
    reply.assert_error(ApiError::ImagesOff);
}

#[tokio::test]
async fn an_export_has_the_images_of_the_page() {
    let server = shared_server().await;
    let mut browser = server.browser();
    let used = samples::png(3, 5);
    let url: String = browser.upload(used.clone()).await.json();
    let unused = samples::gif(300, 5);
    browser.upload(unused.clone()).await;

    let doc = page_with_image(&url);
    let id = browser.open().await.page.id;
    browser.save(&id, &doc).await;
    let sent = serde_json::to_value(&doc).unwrap();
    for zip in [
        browser.json("/export", sent).await,
        browser.get(&format!("/export/{id}.zip")).await,
    ] {
        assert_eq!(zip.status, StatusCode::OK);
        assert_eq!(zip.header("content-length"), zip.body.len().to_string());
        let name = format!("with-image/public{url}");
        assert!(contains(&zip.body, name.as_bytes()));
        assert!(contains(&zip.body, &used) && !contains(&zip.body, &unused));
    }
}

/* --------------------------------- exposure --------------------------------- */

/// A request that sends `parts` of 32 KB, and after them nothing or a byte now and then.
/// It declares its size when it is a single one.
fn endless(parts: usize, trickle: bool) -> Request<Body> {
    let body = futures_util::stream::iter(vec![vec![b'x'; 32 * 1024]; parts]).chain(
        futures_util::stream::unfold((), move |()| async move {
            if !trickle {
                std::future::pending::<()>().await;
            }
            tokio::time::sleep(Duration::from_secs(15)).await;
            Some((vec![b'x'], ()))
        }),
    );
    let mut request = Request::post(CreateDocument::PATH);
    if parts == 1 {
        request = request.header(header::CONTENT_LENGTH, 64 * 1024);
    }
    request
        .body(Body::from_stream(body.map(Ok::<_, std::io::Error>)))
        .unwrap()
}

#[tokio::test]
async fn a_body_that_never_ends_is_given_up() {
    let server = shared_server().await;
    // Only now: the database would seem to take forever.
    tokio::time::pause();
    for (trickle, seconds) in [(false, 20), (true, 180)] {
        let mut browser = server.browser();
        browser.address = "203.0.113.77".into();
        let start = tokio::time::Instant::now();
        let reply = browser.send(endless(2, trickle)).await;
        assert_eq!(reply.status, StatusCode::REQUEST_TIMEOUT);
        assert_eq!(start.elapsed().as_secs(), seconds);
    }
}

#[tokio::test]
async fn large_bodies_of_one_address_wait_for_each_other() {
    let server = shared_server().await;
    tokio::time::pause();
    let send = |parts, trickle| {
        let mut browser = server.browser();
        browser.address = "203.0.113.78".into();
        async move { browser.send(endless(parts, trickle)).await.status }
    };
    // More than a page may be: refused, and what is left to read takes no memory.
    let too_large = futures_util::future::join_all((0..20).map(|_| send(80, true))).await;
    assert_eq!(too_large, [StatusCode::PAYLOAD_TOO_LARGE; 20]);

    let mut large = futures_util::future::join_all((0..10).map(|_| send(2, true))).await;
    large.sort();
    assert_eq!(large[..8], [StatusCode::REQUEST_TIMEOUT; 8]);
    assert_eq!(large[8..], [StatusCode::TOO_MANY_REQUESTS; 2]);

    // A small one does not wait, even with every slot taken.
    let taken = futures_util::future::join_all((0..8).map(|_| send(2, true)));
    let start = tokio::time::Instant::now();
    let small = async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert_eq!(send(1, false).await, StatusCode::REQUEST_TIMEOUT);
        start.elapsed().as_secs()
    };
    assert_eq!(tokio::join!(taken, small).1, 21);
}

#[tokio::test]
async fn only_requests_to_a_known_host_are_answered() {
    for server in [
        accounts_server(Limits::default()).await,
        shared_server().await,
    ] {
        let ask = |method: Method, path: &str, hosts: &[&str]| {
            let mut request = Request::builder().method(method).uri(path);
            for host in hosts {
                request = request.header(header::HOST, *host);
            }
            let request = request
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .header("sec-fetch-site", "same-origin")
                .body(Body::empty())
                .unwrap();
            let router = server.router.clone();
            async move { router.oneshot(request).await.unwrap().status() }
        };
        for (method, path) in [
            (Method::POST, ListDocuments::PATH),
            (Method::GET, "/export/x.zip"),
            (Method::GET, "/"),
        ] {
            for hosts in [
                &["pages.example:3000"][..],
                &["127.0.0.1:3000", "pages.example"],
                &[],
            ] {
                let status = ask(method.clone(), path, hosts).await;
                assert_eq!(status, StatusCode::FORBIDDEN, "{path} {hosts:?}");
            }
        }
        for host in ["127.0.0.1:3000", "localhost:9999", "[::1]:3000"] {
            let status = ask(Method::POST, ListDocuments::PATH, &[host]).await;
            assert_eq!(status, StatusCode::OK, "{host}");
        }
    }
}

#[tokio::test]
async fn a_page_with_too_many_items_is_refused() {
    let server = shared_server().await;
    let mut browser = server.browser();
    let id = browser.create("a").await.json::<OpenDocument>().id;
    let mut doc = json!(page("a"));
    doc["blocks"] = Value::Array(vec![doc["blocks"][0].clone(); 2_000]);
    let body = json!({ "id": id, "doc": doc });
    let reply = browser.json(SaveDocument::PATH, body).await;
    reply.assert_error(ApiError::PageTooComplex);
}

#[test]
fn other_sites_cannot_write_or_frame_and_nothing_is_cached() {
    rendering(async {
        for server in [
            accounts_server(Limits::default()).await,
            shared_server().await,
        ] {
            let mut browser = server.browser();
            for (name, value) in [
                ("sec-fetch-site", "cross-site"),
                ("sec-fetch-site", "same-site"),
                ("origin", "https://evil.example"),
            ] {
                for path in [CreateDocument::PATH, SignOut::PATH, "/export"] {
                    let request = Request::post(path)
                        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                        .header(name, value)
                        .body(Body::from("name=x&locale=en&everywhere=true"))
                        .unwrap();
                    browser
                        .send(request)
                        .await
                        .assert_error(ApiError::CrossSite);
                }
            }
            // Server functions do not answer to a plain link or image.
            for path in [DeleteDocument::PATH, SignOut::PATH, DeleteAccount::PATH] {
                let reply = browser.get(path).await;
                assert!(!reply.status.is_success(), "{path}: {}", reply.status);
            }

            for reply in [
                browser.get("/").await,
                browser.form(ListDocuments::PATH, "").await,
                browser.get("/export/x.zip").await,
                browser.get("/nothing-here").await,
            ] {
                assert_eq!(reply.header("cache-control"), "no-store");
                assert_eq!(reply.header("x-content-type-options"), "nosniff");
                assert!(
                    reply
                        .header("content-security-policy")
                        .contains("frame-ancestors 'none'")
                );
                assert!(!reply.header("referrer-policy").is_empty());
            }
        }
    });
}

#[test]
fn text_of_a_page_cannot_close_the_scripts_around_it() {
    rendering(async {
        let server = accounts_server(Limits::default()).await;
        let mut ana = server.signed_in(1).await;
        let mut doc = page("</script><script>alert(1)</script>");
        let hero = doc.blocks[1].id;
        let text = "<img src=x onerror=alert(2)>";
        doc.get_mut(hero)
            .unwrap()
            .props
            .set_text("title", text.into());
        ana.save_new(DRAFT, &doc).await;
        let home = ana.get("/").await.text();
        assert!(home.contains("alert(1)") && home.contains("alert(2)"));
        assert!(!home.contains("<script>alert(1)"));
        assert!(!home.contains("<img src=x"));
    });
}

#[tokio::test]
async fn shared_pages_work_as_before() {
    let server = shared_server().await;
    let (mut a, mut b) = (server.browser(), server.browser());
    let first = a.open().await;
    assert!(first.saved);
    assert_eq!(b.open().await.page.id, first.page.id);
    assert_eq!(
        b.save(&first.page.id, &page("by b")).await.status,
        StatusCode::OK
    );
    assert_eq!(a.names().await, ["by b"]);
    a.create("two").await;
    assert_eq!(b.names().await, ["two", "by b"]);
    let zip = b.get(&format!("/export/{}.zip", first.page.id)).await;
    assert!(zip.body.starts_with(b"PK"));
    assert!(a.cookies.is_empty() && b.cookies.is_empty());

    // There is nothing to sign in to.
    assert_eq!(a.get(SIGN_IN_PATH).await.status, StatusCode::NOT_FOUND);
    let request = Request::builder()
        .method(Method::POST)
        .uri(CALLBACK_PATH)
        .body(Body::empty())
        .unwrap();
    assert!(!a.send(request).await.status.is_success());
    a.save("missing", &page("x"))
        .await
        .assert_error(ApiError::NotFound);
}
