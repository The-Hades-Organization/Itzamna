use std::sync::Arc;
use std::time::Duration;

use pb_model::{Document, Locale};

use super::*;
use crate::api::ApiError;
use crate::server::config::{BackupConfig, ImageLimits};
use crate::server::image_type::samples;
use crate::server::token::Token;

async fn scratch() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    // The directory does not exist yet: `open` has to create it.
    let store = open(&dir.path().join("nested/test.db")).await;
    (dir, store)
}

async fn open(file: &std::path::Path) -> Store {
    Store::open(&format!("sqlite://{}", file.display()))
        .await
        .unwrap()
}

fn quota() -> Quota {
    Quota {
        max_pages: 3,
        max_page_bytes: 64 * 1024,
        max_db_bytes: 64 * 1024 * 1024,
        may_create: Arc::new(|| Ok(())),
    }
}

fn github(subject: &str, login: &str) -> Identity {
    Identity {
        provider: "github",
        subject: subject.into(),
        login: login.into(),
    }
}

async fn sign_in(store: &Store, subject: &str) -> (Token, User) {
    let accounts = store.accounts();
    let token = accounts
        .sign_in(&github(subject, subject), None)
        .await
        .unwrap();
    let (user, _) = accounts.authenticate(&token).await.unwrap().unwrap();
    (token, user)
}

async fn pages(store: &Store, subject: &str) -> Pages {
    let (_, user) = sign_in(store, subject).await;
    store.pages_of(&user, quota())
}

fn page(name: &str) -> Document {
    let mut doc = Document::starter_in(Locale::En);
    doc.name = name.into();
    doc
}

async fn run(store: &Store, sql: &'static str) {
    sqlx::query(sql).execute(&store.pool).await.unwrap();
}

async fn count(store: &Store) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM documents")
        .fetch_one(&store.pool)
        .await
        .unwrap()
}

async fn stored(pages: &Pages, id: &str) -> Option<Document> {
    pages.find(id).await.unwrap().map(|open| open.doc)
}

async fn names(pages: &Pages) -> Vec<String> {
    let list = pages.list().await.unwrap();
    list.into_iter().map(|d| d.name).collect()
}

/* ---------------------------------- pages ----------------------------------- */

#[tokio::test]
async fn documents_round_trip_through_the_database() {
    let (dir, store) = scratch().await;
    let shared = store.shared_pages();

    // Two first visits at once must end up on the same starter page.
    let starter = Document::starter_in(Locale::PtBr);
    let (a, b) = tokio::join!(shared.latest_or(&starter), shared.latest_or(&starter));
    let first = a.unwrap();
    assert_eq!(first.id, b.unwrap().id);
    assert_eq!(shared.list().await.unwrap().len(), 1);
    assert_eq!(first.doc, starter);

    // Saving is visible to a later load.
    let mut doc = first.doc.clone();
    doc.name = "renamed".into();
    let saved = shared.save(&first.id, &doc).await.unwrap();
    let open = shared.find(&first.id).await.unwrap().unwrap();
    assert_eq!((&open.doc, &open.updated_at), (&doc, &saved.updated_at));

    // Saving to an id that does not exist is an error, not a silent no-op, and
    // nobody chooses the id of a shared page.
    assert_eq!(shared.save("missing", &doc).await, Err(ApiError::NotFound));
    let chosen = shared.save_new(&new_id(), &doc).await;
    assert_eq!(chosen, Err(ApiError::NotFound));
    assert_eq!(shared.find("missing").await, Ok(None));
    assert_eq!(shared.delete("missing").await, Err(ApiError::NotFound));

    // An infinite theme value is refused and leaves the stored page intact.
    let mut broken = doc.clone();
    broken.theme.radius_rem = f32::INFINITY;
    let error = shared.save(&first.id, &broken).await;
    assert_eq!(error, Err(ApiError::InvalidPage));
    assert_eq!(stored(&shared, &first.id).await, Some(doc));

    // An unreadable row does not lock the editor out, nor leak its cause.
    run(
        &store,
        "INSERT INTO documents (id, name, doc_json, updated_at)
         VALUES ('bad', 'bad', '{}', '9999-01-01 00:00:00')",
    )
    .await;
    assert_eq!(shared.latest_or(&starter).await.unwrap().id, first.id);
    assert_eq!(shared.find("bad").await, Err(ApiError::Internal));

    let created = shared.create(&page("new")).await.unwrap();
    assert_eq!(stored(&shared, &created.id).await, Some(page("new")));

    let journal: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&store.pool)
        .await
        .unwrap();
    assert_eq!(journal, "wal");

    store.close().await;
    assert!(
        !dir.path().join("nested/test.db-wal").exists(),
        "the WAL was not folded back"
    );
}

#[tokio::test]
async fn an_account_never_reaches_the_pages_of_another() {
    let (_dir, store) = scratch().await;
    let (ana, bia) = (pages(&store, "1").await, pages(&store, "2").await);
    let shared = store.shared_pages();
    let id = ana.create(&page("secret")).await.unwrap().id;

    for other in [&bia, &shared] {
        assert_eq!(other.list().await.unwrap(), []);
        assert_eq!(other.latest().await.unwrap(), None);
        assert_eq!(other.find(&id).await.unwrap(), None);
        let stolen = other.save(&id, &page("stolen")).await;
        assert_eq!(stolen, Err(ApiError::NotFound));
        assert_eq!(other.delete(&id).await, Err(ApiError::NotFound));
    }

    // Proposing the id of a foreign page behaves like proposing a free one.
    let first = bia.save_new(&id, &page("mine")).await.unwrap();
    let second = bia.recover(&id, None, &page("other")).await.unwrap();
    assert!(first.id != id && second.id != id && first.id != second.id);
    assert_eq!(stored(&ana, &id).await, Some(page("secret")));
    assert_eq!(names(&ana).await, ["secret"]);
}

#[tokio::test]
async fn lists_use_the_index() {
    let (_dir, store) = scratch().await;
    let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(
        "EXPLAIN QUERY PLAN SELECT id FROM documents
         WHERE owner_id IS ? ORDER BY updated_at DESC LIMIT 200",
    )
    .bind("someone")
    .fetch_all(&store.pool)
    .await
    .unwrap();
    assert_eq!(plan.len(), 1, "{plan:?}");
    assert!(
        plan[0].3.contains("idx_documents_owner_updated"),
        "{plan:?}"
    );
}

#[tokio::test]
async fn repeating_the_first_save_creates_one_page() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let draft = new_id();
    let (a, b) = (page("a"), page("b"));
    let (first, second) = tokio::join!(ana.save_new(&draft, &a), ana.save_new(&draft, &b));
    let id = first.unwrap().id;
    assert_eq!(id, second.unwrap().id);
    ana.save_new(&draft, &page("c")).await.unwrap();
    assert_eq!(names(&ana).await, ["c"]);

    for bad in ["", "../etc", "missing"] {
        let error = ana.save_new(bad, &page("x")).await;
        assert_eq!(error, Err(ApiError::InvalidPage));
    }
}

#[tokio::test]
async fn a_draft_is_adopted_once_and_never_overwrites() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let draft = new_id();
    let doc = page("draft");

    // Two tabs adopt the same draft at once.
    let (a, b) = tokio::join!(
        ana.recover(&draft, None, &doc),
        ana.recover(&draft, None, &doc)
    );
    let id = a.unwrap().id;
    assert_eq!(id, b.unwrap().id);

    // The page was edited since, and the draft is still in some browser.
    ana.save(&id, &page("edited")).await.unwrap();
    assert_eq!(ana.recover(&draft, None, &doc).await.unwrap().id, id);
    assert_eq!(names(&ana).await, ["edited"]);

    // A tab left open went on editing the draft: that is a page of its own.
    let later = ana.recover(&draft, None, &page("later")).await.unwrap();
    assert_ne!(later.id, id);
    assert_eq!(names(&ana).await, ["later", "edited"]);
}

#[tokio::test]
async fn edits_kept_by_the_browser_go_back_to_their_page_if_it_did_not_change() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let base = ana.create(&page("v1")).await.unwrap();

    let mine = Some(&*base.updated_at);
    let saved = ana.recover(&base.id, mine, &page("v2")).await.unwrap();
    assert_eq!(saved.id, base.id);
    assert_eq!(names(&ana).await, ["v2"]);
    // The answer was lost and the browser tries again.
    let again = ana.recover(&base.id, mine, &page("v2")).await.unwrap();
    assert_eq!(again, saved);

    // Another device changed the page meanwhile: both versions stay.
    let copy = ana.recover(&base.id, mine, &page("late")).await.unwrap();
    assert_ne!(copy.id, base.id);
    assert_eq!(names(&ana).await, ["late", "v2"]);

    // Deleted meanwhile: the edits still have a place.
    ana.delete(&base.id).await.unwrap();
    let base = Some(&*saved.updated_at);
    ana.recover(&saved.id, base, &page("orphan")).await.unwrap();
    assert_eq!(names(&ana).await, ["orphan", "late"]);
}

#[tokio::test]
async fn a_new_page_comes_first_even_if_the_clock_is_behind() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    ana.create(&page("old")).await.unwrap();
    sqlx::query("UPDATE documents SET updated_at = '2999-01-01 00:00:00.000'")
        .execute(&store.pool)
        .await
        .unwrap();
    ana.create(&page("new")).await.unwrap();
    assert_eq!(names(&ana).await, ["new", "old"]);
}

#[tokio::test]
async fn limits_hold_under_simultaneous_writes() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let doc = page("x");
    let r = tokio::join!(
        ana.create(&doc),
        ana.create(&doc),
        ana.create(&doc),
        ana.create(&doc),
        ana.create(&doc),
    );
    let results = [r.0, r.1, r.2, r.3, r.4];
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 3);
    assert!(results.contains(&Err(ApiError::TooManyPages { limit: 3 })));
    assert_eq!(count(&store).await, 3);
    let id = &ana.list().await.unwrap()[0].id;
    ana.save(id, &page("still editable")).await.unwrap();

    // The limit is per account, and does not exist for shared pages.
    pages(&store, "2").await.create(&doc).await.unwrap();
    for _ in 0..5 {
        store.shared_pages().create(&doc).await.unwrap();
    }
}

#[tokio::test]
async fn a_page_has_a_maximum_size() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let id = ana.create(&page("x")).await.unwrap().id;
    let big = page(&"x".repeat(64 * 1024));
    let error = Err(ApiError::PageTooLarge { limit_kb: 64 });
    assert_eq!(ana.save(&id, &big).await, error);
    assert_eq!(stored(&ana, &id).await, Some(page("x")));
    store.shared_pages().create(&big).await.unwrap();
}

#[tokio::test]
async fn a_full_database_only_takes_edits_that_do_not_grow() {
    let (_dir, store) = scratch().await;
    let (_, user) = sign_in(&store, "1").await;
    let roomy = store.pages_of(&user, quota());
    let id = roomy.create(&page("a longer name")).await.unwrap().id;
    let full = store.pages_of(
        &user,
        Quota {
            max_db_bytes: 1,
            ..quota()
        },
    );
    assert_eq!(full.create(&page("x")).await, Err(ApiError::StorageFull));
    let grown = full.save(&id, &page("an even longer name")).await;
    assert_eq!(grown, Err(ApiError::StorageFull));
    assert_eq!(stored(&full, &id).await, Some(page("a longer name")));
    full.save(&id, &page("shorter")).await.unwrap();
}

/* --------------------------------- accounts --------------------------------- */

#[tokio::test]
async fn the_account_follows_the_id_and_not_the_login() {
    let (_dir, store) = scratch().await;
    let accounts = store.accounts();
    let user = async |identity: Identity| {
        let token = accounts.sign_in(&identity, None).await.unwrap();
        accounts.authenticate(&token).await.unwrap().unwrap().0
    };
    let ana = user(github("1", "ana")).await;
    let renamed = user(github("1", "ana-maria")).await;
    assert_eq!(renamed.id(), ana.id());
    assert_eq!(renamed.login(), "ana-maria");

    // Somebody else takes the login that was given up.
    let impostor = user(github("2", "ana")).await;
    assert_ne!(impostor.id(), ana.id());
}

#[tokio::test]
async fn sessions_can_be_ended_one_by_one_or_all_at_once() {
    let (_dir, store) = scratch().await;
    let accounts = store.accounts();
    let is_valid = async |token: &Token| accounts.authenticate(token).await.unwrap().is_some();
    let (laptop, user) = sign_in(&store, "1").await;
    let (phone, _) = sign_in(&store, "1").await;
    let (tablet, _) = sign_in(&store, "1").await;
    let (other, _) = sign_in(&store, "2").await;

    accounts.sign_out(&laptop).await.unwrap();
    assert!(!is_valid(&laptop).await && is_valid(&phone).await);

    // Signing in again in the same browser replaces its session.
    let rotated = accounts
        .sign_in(&github("1", "1"), Some(&phone))
        .await
        .unwrap();
    assert!(!is_valid(&phone).await && is_valid(&rotated).await);

    accounts.sign_out_everywhere(&user).await.unwrap();
    assert!(!is_valid(&rotated).await && !is_valid(&tablet).await);
    assert!(is_valid(&other).await);

    let tokens: Vec<String> = sqlx::query_scalar("SELECT token_hash FROM sessions")
        .fetch_all(&store.pool)
        .await
        .unwrap();
    assert_eq!(tokens, [other.hash()], "only the hash is stored");
}

#[tokio::test]
async fn sessions_expire_unless_used_and_pages_never_do() {
    let (_dir, store) = scratch().await;
    let accounts = store.accounts();
    let (token, user) = sign_in(&store, "1").await;
    let ana = store.pages_of(&user, quota());
    let id = ana.create(&page("old")).await.unwrap().id;
    run(
        &store,
        "UPDATE documents SET updated_at = '2000-01-01 00:00:00'",
    )
    .await;

    let extended = async || accounts.authenticate(&token).await.unwrap().map(|(_, e)| e);
    assert_eq!(extended().await, Some(false));
    run(
        &store,
        "UPDATE sessions SET last_used_at = datetime('now', '-2 days'),
         expires_at = datetime('now', '+1 hour')",
    )
    .await;
    assert_eq!(extended().await, Some(true));
    assert_eq!(extended().await, Some(false), "at most once a day");
    let days: i64 = sqlx::query_scalar(
        "SELECT CAST(round(julianday(expires_at) - julianday('now')) AS INTEGER) FROM sessions",
    )
    .fetch_one(&store.pool)
    .await
    .unwrap();
    assert_eq!(days, i64::from(SESSION_DAYS));

    run(&store, "UPDATE sessions SET expires_at = datetime('now')").await;
    assert_eq!(extended().await, None);
    assert_eq!(accounts.remove_expired_sessions().await.unwrap(), 1);
    assert_eq!(stored(&ana, &id).await, Some(page("old")));
}

#[tokio::test]
async fn deleting_an_account_takes_only_what_is_its_own() {
    let (_dir, store) = scratch().await;
    let (token, user) = sign_in(&store, "1").await;
    let ana = store.pages_of(&user, quota());
    ana.create(&page("mine")).await.unwrap();
    let bia = pages(&store, "2").await;
    bia.create(&page("hers")).await.unwrap();
    store.shared_pages().create(&page("shared")).await.unwrap();

    let accounts = store.accounts();
    accounts.delete_account(&user).await.unwrap();
    assert_eq!(accounts.authenticate(&token).await.unwrap(), None);
    assert_eq!(names(&bia).await, ["hers"]);
    assert_eq!(count(&store).await, 2);
    // A request that was already past the door cannot write for a ghost.
    assert_eq!(ana.create(&page("x")).await, Err(ApiError::Internal));

    let (_, again) = sign_in(&store, "1").await;
    assert_ne!(again.id(), user.id());
}

/* ------------------------------ schema, backups ------------------------------ */

/// The schema as it was before accounts, with the statements builds from that time
/// run when they start.
const OLD_SCHEMA: [&str; 2] = [
    "CREATE TABLE IF NOT EXISTS documents (
        id         TEXT PRIMARY KEY,
        name       TEXT NOT NULL,
        doc_json   TEXT NOT NULL,
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    )",
    "CREATE INDEX IF NOT EXISTS idx_documents_updated ON documents(updated_at DESC)",
];

#[tokio::test]
async fn an_old_database_opens_with_its_pages_shared() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("old.db");
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .create_if_missing(true);
    let old = SqlitePool::connect_with(options.clone()).await.unwrap();
    for sql in OLD_SCHEMA {
        sqlx::query(sql).execute(&old).await.unwrap();
    }
    for (id, updated) in [
        ("one", "2025-01-01 00:00:00"),
        ("two", "2025-02-02 00:00:00"),
    ] {
        sqlx::query("INSERT INTO documents VALUES (?1, ?1, ?2, '2024-12-31 00:00:00', ?3)")
            .bind(id)
            .bind(serde_json::to_string(&page(id)).unwrap())
            .bind(updated)
            .execute(&old)
            .await
            .unwrap();
    }
    old.close().await;

    // Opening twice: the second time there is nothing left to do.
    for _ in 0..2 {
        let store = open(&file).await;
        let shared = store.shared_pages();
        let list = shared.list().await.unwrap();
        let list: Vec<_> = list.iter().map(|d| (&*d.id, &*d.updated_at)).collect();
        assert_eq!(
            list,
            [
                ("two", "2025-02-02 00:00:00"),
                ("one", "2025-01-01 00:00:00")
            ]
        );
        assert_eq!(stored(&shared, "one").await, Some(page("one")));

        let ana = pages(&store, "1").await;
        assert_eq!(ana.list().await.unwrap(), []);
        assert_eq!(ana.find("one").await.unwrap(), None);
        store.close().await;
    }

    // Rolling back to an old build keeps working.
    let old = SqlitePool::connect_with(options).await.unwrap();
    for sql in OLD_SCHEMA {
        sqlx::query(sql).execute(&old).await.unwrap();
    }
    sqlx::query("INSERT INTO documents (id, name, doc_json) VALUES ('three', 'three', '{}')")
        .execute(&old)
        .await
        .unwrap();
    old.close().await;
    let store = open(&file).await;
    assert_eq!(names(&store.shared_pages()).await, ["three", "two", "one"]);
}

#[tokio::test]
async fn a_backup_restores_accounts_and_pages_but_no_session() {
    let (dir, store) = scratch().await;
    let config = BackupConfig {
        dir: dir.path().join("copies/daily"),
        keep: 2,
        every: Duration::from_secs(3600),
    };
    let (token, user) = sign_in(&store, "1").await;
    let ana = store.pages_of(&user, quota());
    ana.create(&page("kept")).await.unwrap();
    store.shared_pages().create(&page("shared")).await.unwrap();

    let backup = store.back_up_if_due(&config).await.unwrap().unwrap();
    assert_eq!(store.back_up_if_due(&config).await.unwrap(), None);

    // Disaster, and then the steps documented in docs/deploy.md.
    store.accounts().delete_account(&user).await.unwrap();
    store.close().await;
    let database = dir.path().join("nested/test.db");
    std::fs::remove_file(&database).unwrap();
    std::fs::copy(&backup, &database).unwrap();

    let store = open(&database).await;
    assert_eq!(store.accounts().authenticate(&token).await.unwrap(), None);
    let (_, same) = sign_in(&store, "1").await;
    assert_eq!(same.id(), user.id());
    let ana = store.pages_of(&same, quota());
    assert_eq!(names(&ana).await, ["kept"]);
    assert_eq!(names(&store.shared_pages()).await, ["shared"]);
    ana.create(&page("after")).await.unwrap();
}

#[tokio::test]
async fn only_the_newest_backups_are_kept() {
    let (dir, store) = scratch().await;
    let config = BackupConfig {
        dir: dir.path().join("copies"),
        keep: 2,
        every: Duration::ZERO,
    };
    std::fs::create_dir(&config.dir).unwrap();
    std::fs::write(config.dir.join("notes.txt"), "mine").unwrap();
    std::fs::write(config.dir.join("unfinished.tmp"), "cut short").unwrap();
    let mut made = Vec::new();
    for _ in 0..4 {
        made.push(store.back_up_if_due(&config).await.unwrap().unwrap());
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let mut left: Vec<_> = std::fs::read_dir(&config.dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    left.sort();
    assert_eq!(left[..2], made[2..]);
    assert!(
        left[2].ends_with("notes.txt") && left.len() == 3,
        "{left:?}"
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&made[3]).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}

/* ------------------------------- page format -------------------------------- */

/// The dump of a database that release 0.1.0 made: a page with every block and the
/// starter page in Portuguese.
const RELEASE_0_1_0: &str = include_str!("fixtures/0.1.0.sql");
const ENGLISH_PAGE: &str = "c0a1aad7-ec51-4337-9dbf-28f0e95e0e9f";

async fn database_of_0_1_0() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("0.1.0.db");
    let options = SqliteConnectOptions::new()
        .filename(&file)
        .create_if_missing(true);
    let old = SqlitePool::connect_with(options).await.unwrap();
    sqlx::raw_sql(RELEASE_0_1_0).execute(&old).await.unwrap();
    old.close().await;
    (dir, file)
}

async fn json_of(store: &Store, id: &str) -> serde_json::Value {
    let json: String = sqlx::query_scalar("SELECT doc_json FROM documents WHERE id = ?")
        .bind(id)
        .fetch_one(&store.pool)
        .await
        .unwrap();
    serde_json::from_str(&json).unwrap()
}

#[tokio::test]
async fn pages_of_0_1_0_open_whole_and_are_upgraded_by_the_next_save() {
    let (_dir, file) = database_of_0_1_0().await;
    let store = open(&file).await;
    let shared = store.shared_pages();
    assert_eq!(
        names(&shared).await,
        ["Minha landing page", "My landing page"]
    );
    let latest = shared.latest().await.unwrap().unwrap();
    assert_eq!(latest.doc.lang, Locale::PtBr);

    let mut old = json_of(&store, ENGLISH_PAGE).await;
    assert_eq!(old.get("format"), None);
    let open = shared.find(ENGLISH_PAGE).await.unwrap().unwrap();
    assert_eq!(open.doc.blocks.len(), pb_model::BlockKind::ALL.len());
    assert_eq!(
        json_of(&store, ENGLISH_PAGE).await,
        old,
        "opening a page wrote to it"
    );

    shared.save(ENGLISH_PAGE, &open.doc).await.unwrap();
    old["format"] = pb_model::FORMAT.into();
    assert_eq!(json_of(&store, ENGLISH_PAGE).await, old);
    assert_eq!(stored(&shared, ENGLISH_PAGE).await, Some(open.doc));
}

#[tokio::test]
async fn a_page_of_a_newer_format_is_neither_opened_nor_overwritten() {
    let (_dir, store) = scratch().await;
    let shared = store.shared_pages();
    let readable = shared.create(&page("readable")).await.unwrap().id;
    let newer = shared.create(&page("newer")).await.unwrap().id;
    run(
        &store,
        "UPDATE documents SET doc_json = json_set(doc_json, '$.format', 99)
         WHERE name = 'newer'",
    )
    .await;
    let before = json_of(&store, &newer).await;

    assert_eq!(shared.find(&newer).await, Err(ApiError::NewerFormat));
    let save = shared.save(&newer, &page("older")).await;
    assert_eq!(save, Err(ApiError::NewerFormat));
    assert_eq!(json_of(&store, &newer).await, before);

    // The others go on working, and without others it is an error and not a new page.
    let starter = page("starter");
    assert_eq!(shared.latest_or(&starter).await.unwrap().id, readable);
    shared.delete(&readable).await.unwrap();
    let error = shared.latest_or(&starter).await;
    assert_eq!(error, Err(ApiError::NewerFormat));
    assert_eq!(count(&store).await, 1);
}

#[tokio::test]
async fn a_database_of_a_newer_version_is_refused_untouched() {
    let (dir, store) = scratch().await;
    let version: i64 = sqlx::query_scalar("PRAGMA user_version")
        .fetch_one(&store.pool)
        .await
        .unwrap();
    assert_eq!(version, SCHEMA);
    run(&store, "PRAGMA user_version = 99").await;
    run(&store, "DROP INDEX idx_documents_owner_updated").await;
    store.close().await;

    let file = dir.path().join("nested/test.db");
    let error = Store::open(&format!("sqlite://{}", file.display())).await;
    let error = error.err().unwrap().to_string();
    assert!(error.contains("newer version"), "{error}");
    let left = SqlitePool::connect_with(SqliteConnectOptions::new().filename(&file))
        .await
        .unwrap();
    let indexes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_schema WHERE name = 'idx_documents_owner_updated'",
    )
    .fetch_one(&left)
    .await
    .unwrap();
    assert_eq!(indexes, 0);
}

#[tokio::test]
async fn work_that_0_1_0_already_stored_is_not_stored_again() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let (saved, draft, copy) = (new_id(), new_id(), new_id());
    // As 0.1.0 leaves them: a draft, and a page made of edits that found another version.
    let doc = page("kept");
    let first = ana.save_new(&draft, &doc).await.unwrap();
    let second = ana.recover(&copy, Some("gone"), &doc).await.unwrap();
    run(
        &store,
        "UPDATE documents SET doc_json = json_remove(doc_json, '$.format')",
    )
    .await;
    assert_eq!(ana.recover(&draft, None, &doc).await, Ok(first));
    assert_eq!(ana.recover(&copy, Some("gone"), &doc).await, Ok(second));
    assert_eq!(count(&store).await, 2);
    ana.recover(&saved, None, &doc).await.unwrap();
    assert_eq!(count(&store).await, 3);
}

#[tokio::test]
async fn edits_of_a_page_that_became_newer_get_a_page_of_their_own() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let first = ana.create(&page("newer")).await.unwrap();
    run(
        &store,
        "UPDATE documents SET doc_json = json_set(doc_json, '$.format', 99)",
    )
    .await;
    let edits = page("edits");
    let base = Some(first.updated_at.as_str());
    let own = ana.recover(&first.id, base, &edits).await.unwrap();
    assert_ne!(own.id, first.id);
    assert_eq!(stored(&ana, &own.id).await, Some(edits));
    assert_eq!(ana.find(&first.id).await, Err(ApiError::NewerFormat));
}

/* ---------------------------------- images ---------------------------------- */

fn image_limits() -> ImageLimits {
    ImageLimits::default()
}

/// A page whose text has the address of an image.
fn page_using(url: &str) -> Document {
    page(&format!("see {url}"))
}

async fn image_count(store: &Store) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM images")
        .fetch_one(&store.pool)
        .await
        .unwrap()
}

/// Moves the clock of the images that no page uses.
async fn a_week_goes_by(store: &Store) {
    store.sweeps.forget();
    run(
        store,
        "UPDATE images SET unused_since = datetime(unused_since, '-8 days')",
    )
    .await;
}

#[tokio::test]
async fn an_image_is_deleted_a_week_after_the_last_page_lets_go_of_it() {
    let (_dir, store) = scratch().await;
    let (ana, bia) = (pages(&store, "1").await, pages(&store, "2").await);
    let limits = image_limits();
    let url = ana
        .images()
        .add(&samples::png(1, 1), &limits)
        .await
        .unwrap();
    let id = ana.create(&page_using(&url)).await.unwrap().id;
    let never_used = ana.images().add(&samples::png(2, 2), &limits).await;
    // Somebody else naming it does not keep it.
    bia.create(&page_using(&never_used.unwrap())).await.unwrap();

    assert_eq!(store.remove_unused_images().await.unwrap(), 0);
    assert_eq!(image_count(&store).await, 2);
    a_week_goes_by(&store).await;
    assert_eq!(store.remove_unused_images().await.unwrap(), 1);
    let file = url.strip_prefix("/images/").unwrap();
    assert!(ana.images().find(file).await.unwrap().is_some());

    // Removed from the page, and back before the week ends.
    ana.save(&id, &page("without")).await.unwrap();
    assert_eq!(store.remove_unused_images().await.unwrap(), 0);
    ana.save(&id, &page_using(&url)).await.unwrap();
    a_week_goes_by(&store).await;
    assert_eq!(store.remove_unused_images().await.unwrap(), 0);
    a_week_goes_by(&store).await;
    assert_eq!(store.remove_unused_images().await.unwrap(), 0);

    ana.delete(&id).await.unwrap();
    assert_eq!(store.remove_unused_images().await.unwrap(), 0);
    a_week_goes_by(&store).await;
    assert_eq!(store.remove_unused_images().await.unwrap(), 1);
    assert_eq!(image_count(&store).await, 0);
}

#[tokio::test]
async fn images_have_a_limit_of_their_own_and_make_room_when_full() {
    let (_dir, store) = scratch().await;
    let ana = pages(&store, "1").await;
    let limits = ImageLimits {
        max_images: 2,
        ..image_limits()
    };
    let images = ana.images();
    images.add(&samples::png(1, 1), &limits).await.unwrap();
    images.add(&samples::png(2, 2), &limits).await.unwrap();
    let third = samples::png(3, 3);
    let full = Err(ApiError::TooManyImages { limit: 2 });
    assert_eq!(images.add(&third, &limits).await, full);
    // Looking for room again has to wait, even if now there would be some.
    let old = "UPDATE images SET unused_since = datetime('now', '-2 days')";
    run(&store, old).await;
    assert_eq!(images.add(&third, &limits).await, full);
    // One that is already there takes nothing.
    assert!(images.add(&samples::png(2, 2), &limits).await.is_ok());
    // The first was seen unused, and that was over a day ago.
    a_week_goes_by(&store).await;
    assert!(images.add(&third, &limits).await.is_ok());

    let small = ImageLimits {
        max_images: 9,
        max_images_mb: 0,
        ..limits
    };
    let error = images.add(&samples::png(4, 4), &small).await;
    assert_eq!(error, Err(ApiError::ImageSpaceFull { limit_mb: 0 }));
    let small = ImageLimits {
        max_images: 9,
        max_all_images_mb: 0,
        ..limits
    };
    let error = images.add(&samples::png(4, 4), &small).await;
    assert_eq!(error, Err(ApiError::NoRoomForImages));
    let error = store.shared_pages().images();
    let error = error.add(&samples::png(4, 4), &small).await;
    assert_eq!(error, Err(ApiError::NoRoomForImages));
}

#[tokio::test]
async fn images_do_not_use_up_the_space_of_the_pages() {
    let (_dir, store) = scratch().await;
    let (_, user) = sign_in(&store, "1").await;
    let mb = 1024 * 1024;
    let ana = store.pages_of(
        &user,
        Quota {
            max_db_bytes: mb,
            ..quota()
        },
    );
    let mut large = samples::png(1, 1);
    large.resize(3 * mb as usize / 2, 0);
    ana.images().add(&large, &image_limits()).await.unwrap();
    ana.create(&page("still fits")).await.unwrap();
}

#[tokio::test]
async fn images_go_with_the_backup_and_with_the_account() {
    let (dir, store) = scratch().await;
    let (_, user) = sign_in(&store, "1").await;
    let ana = store.pages_of(&user, quota());
    let image = samples::webp(b"VP8X", &[0; 10]);
    let url = ana.images().add(&image, &image_limits()).await.unwrap();
    let config = BackupConfig {
        dir: dir.path().join("copies"),
        keep: 1,
        every: Duration::ZERO,
    };
    let backup = store.back_up_if_due(&config).await.unwrap().unwrap();

    store.accounts().delete_account(&user).await.unwrap();
    assert_eq!(image_count(&store).await, 0);

    let restored = open(&backup).await;
    let (_, same) = sign_in(&restored, "1").await;
    let file = url.strip_prefix("/images/").unwrap();
    let images = restored.pages_of(&same, quota()).images();
    let found = images.find(file).await.unwrap().unwrap();
    assert_eq!(images.piece(&found, 0).await.unwrap(), image);
}
