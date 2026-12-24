//! Pages kept in the storage of the browser: drafts of people without an account,
//! and edits the server could not take yet.
//!
//! Every page has an entry of its own, so two tabs with different drafts do not
//! erase each other. Everything here is a no-op outside a browser.

use pb_model::Document;
use serde::{Deserialize, Serialize};

const PREFIX: &str = "itzamna_page:";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// Id of the account the page belongs to. `None` for a draft, which goes to
    /// whoever signs in. Without this, somebody else using the same browser would
    /// get edits that are not theirs.
    pub owner: Option<String>,
    pub id: String,
    /// Version of the page the edits were made on, if the server has one.
    pub base: Option<String>,
    pub doc: Document,
    /// When it was kept, in milliseconds.
    pub at: f64,
}

pub fn now() -> f64 {
    #[cfg(feature = "hydrate")]
    return web_sys::js_sys::Date::now();
    #[cfg(not(feature = "hydrate"))]
    0.0
}

#[cfg(feature = "hydrate")]
fn storage() -> Option<web_sys::Storage> {
    leptos::prelude::window().local_storage().ok().flatten()
}

/// Whether the browser took it. It refuses when storage is blocked or full.
pub fn keep(kept: &Kept) -> bool {
    #[cfg(feature = "hydrate")]
    if let (Some(storage), Ok(json)) = (storage(), serde_json::to_string(kept)) {
        let key = format!("{PREFIX}{}", kept.id);
        return storage.set_item(&key, &json).is_ok();
    }
    let _ = (kept, PREFIX);
    false
}

/// Everything kept, oldest first, each with the text it was read from.
pub fn all() -> Vec<(String, Kept)> {
    #[cfg_attr(not(feature = "hydrate"), expect(unused_mut))]
    let mut found: Vec<(String, Kept)> = Vec::new();
    #[cfg(feature = "hydrate")]
    if let Some(storage) = storage() {
        for i in 0..storage.length().unwrap_or(0) {
            if let Ok(Some(key)) = storage.key(i)
                && key.starts_with(PREFIX)
                && let Ok(Some(json)) = storage.get_item(&key)
                && let Ok(kept) = serde_json::from_str(&json)
            {
                found.push((json, kept));
            }
        }
        found.sort_by(|a, b| a.1.at.total_cmp(&b.1.at));
    }
    found
}

pub fn forget(id: &str) {
    #[cfg(feature = "hydrate")]
    if let Some(storage) = storage() {
        let _ = storage.remove_item(&format!("{PREFIX}{id}"));
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = id;
}

/// Forgets a page unless another tab changed it since `json` was read.
pub fn forget_unchanged(id: &str, json: &str) {
    #[cfg(feature = "hydrate")]
    if let Some(storage) = storage()
        && storage.get_item(&format!("{PREFIX}{id}")) == Ok(Some(json.into()))
    {
        forget(id);
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (id, json);
}

/// Forgets what belongs to an account that was deleted.
pub fn forget_account(owner: &str) {
    for (_, kept) in all() {
        if kept.owner.as_deref() == Some(owner) {
            forget(&kept.id);
        }
    }
}
