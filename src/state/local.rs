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

/// Where a page is kept. An entry of a newer version stays for that version to read:
/// what this one keeps of the same page goes next to it.
#[cfg(feature = "hydrate")]
fn key(storage: &web_sys::Storage, id: &str) -> String {
    let key = format!("{PREFIX}{id}");
    match storage.get_item(&key) {
        Ok(Some(json)) if is_newer(&json) => format!("{key}:{}", pb_model::FORMAT),
        _ => key,
    }
}

/// Whether the browser took it. It refuses when storage is blocked or full.
pub fn keep(kept: &Kept) -> bool {
    #[cfg(feature = "hydrate")]
    if let (Some(storage), Ok(json)) = (storage(), serde_json::to_string(kept)) {
        return storage.set_item(&key(&storage, &kept.id), &json).is_ok();
    }
    let _ = (kept, PREFIX);
    false
}

/// The key and the text of every entry.
fn entries() -> Vec<(String, String)> {
    #[cfg_attr(not(feature = "hydrate"), expect(unused_mut))]
    let mut found = Vec::new();
    #[cfg(feature = "hydrate")]
    if let Some(storage) = storage() {
        for i in 0..storage.length().unwrap_or(0) {
            if let Ok(Some(key)) = storage.key(i)
                && key.starts_with(PREFIX)
                && let Ok(Some(json)) = storage.get_item(&key)
            {
                found.push((key, json));
            }
        }
    }
    found
}

/// Everything kept, oldest first, each with the text it was read from.
pub fn all() -> Vec<(String, Kept)> {
    let mut found: Vec<(String, Kept)> = entries()
        .into_iter()
        .filter_map(|(_, json)| {
            let kept = serde_json::from_str(&json).ok()?;
            Some((json, kept))
        })
        .collect();
    found.sort_by(|a, b| a.1.at.total_cmp(&b.1.at));
    found
}

/// Whether a newer version kept something for `account`, or a draft for whoever comes.
/// [`all`] leaves it out.
pub fn any_newer(account: Option<&str>) -> bool {
    entries().iter().any(|(_, json)| {
        is_newer(json) && owner_of(json).is_none_or(|owner| Some(&*owner) == account)
    })
}

fn is_newer(json: &str) -> bool {
    serde_json::from_str::<Kept>(json).is_err_and(|e| pb_model::is_newer_format(&e.to_string()))
}

/// The owner of an entry, even of one that cannot be read whole.
fn owner_of(json: &str) -> Option<String> {
    let entry: serde_json::Value = serde_json::from_str(json).ok()?;
    entry.get("owner")?.as_str().map(str::to_owned)
}

pub fn forget(id: &str) {
    #[cfg(feature = "hydrate")]
    if let Some(storage) = storage() {
        let _ = storage.remove_item(&key(&storage, id));
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = id;
}

/// Forgets a page unless another tab changed it since `json` was read. Looks for the text
/// and not in [`key`], which another version may have chosen differently.
pub fn forget_unchanged(id: &str, json: &str) {
    for (key, kept) in entries() {
        if key.starts_with(&format!("{PREFIX}{id}")) && kept == json {
            #[cfg(feature = "hydrate")]
            if let Some(storage) = storage() {
                let _ = storage.remove_item(&key);
            }
        }
    }
}

/// Forgets what belongs to an account that was deleted, whatever version kept it.
pub fn forget_account(owner: &str) {
    for (key, json) in entries() {
        if owner_of(&json).as_deref() == Some(owner) {
            #[cfg(feature = "hydrate")]
            if let Some(storage) = storage() {
                let _ = storage.remove_item(&key);
            }
            #[cfg(not(feature = "hydrate"))]
            let _ = key;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Written by release 0.1.0 in a browser.
    const DRAFT: &str = include_str!("fixtures/draft-0.1.0.json");

    #[test]
    fn a_draft_kept_by_0_1_0_opens() {
        let kept: Kept = serde_json::from_str(DRAFT).unwrap();
        assert_eq!((kept.owner, kept.base), (None, None));
        assert_eq!(kept.doc.blocks.len(), 9);
        assert!(!is_newer(DRAFT));
    }

    #[test]
    fn a_draft_of_a_newer_version_is_recognized() {
        let mut draft: serde_json::Value = serde_json::from_str(DRAFT).unwrap();
        draft["doc"]["format"] = 99.into();
        assert!(is_newer(&draft.to_string()));
        assert_eq!(owner_of(&draft.to_string()), None);
        draft["owner"] = "ana".into();
        assert_eq!(owner_of(&draft.to_string()).as_deref(), Some("ana"));
        assert!(!is_newer("{}"));
    }
}
