//! Keeps the keyboard where it was when an edit rebuilds the element that has the focus.
//!
//! The panel and the canvas are made again after each edit. Without this, the focus would
//! go back to the start of the page, and whoever uses the keyboard would start over.

use leptos::html::Div;
use leptos::prelude::*;
use pb_model::BlockId;

use crate::state::{EditorState, Panel};

/// Remembers which control of a panel has the focus, by its position.
#[derive(Clone, Copy)]
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub struct FocusKeeper {
    panel: NodeRef<Div>,
    /// `None` when the last thing used was not the keyboard.
    last: StoredValue<Option<usize>>,
    /// Where Tab was going when the panel was rebuilt under it.
    step: StoredValue<isize>,
}

impl FocusKeeper {
    pub fn new(panel: NodeRef<Div>) -> Self {
        let keeper = Self {
            panel,
            last: StoredValue::new(None),
            step: StoredValue::new(0),
        };
        #[cfg(feature = "hydrate")]
        Effect::new(move |_| {
            window_event_listener(leptos::ev::pointerdown, move |_| {
                keeper.last.set_value(None)
            });
        });
        keeper
    }

    pub fn on_key(&self, ev: &web_sys::KeyboardEvent) {
        self.step
            .set_value(match (ev.key().as_str(), ev.shift_key()) {
                ("Tab", false) => 1,
                ("Tab", true) => -1,
                _ => 0,
            });
        #[cfg(feature = "hydrate")]
        self.last.set_value(self.position());
    }

    /// Call it when the panel is about to be rebuilt.
    pub fn restore(&self) {
        #[cfg(feature = "hydrate")]
        {
            let keeper = *self;
            request_animation_frame(move || keeper.focus());
        }
    }

    #[cfg(feature = "hydrate")]
    fn position(&self) -> Option<usize> {
        let active = document().active_element()?;
        let panel = self.panel.try_get_untracked().flatten()?;
        controls(&panel)
            .iter()
            .position(|control| **control == active)
    }

    #[cfg(feature = "hydrate")]
    fn focus(&self) {
        let Some(Some(last)) = self.last.try_get_value() else {
            return;
        };
        let Some(panel) = self.panel.try_get_untracked().flatten() else {
            return;
        };
        if is_somewhere() {
            return;
        }
        let controls = controls(&panel);
        let to = last.saturating_add_signed(self.step.get_value());
        if let Some(control) = controls.get(to.min(controls.len().saturating_sub(1))) {
            let _ = control.focus();
        }
        self.step.set_value(0);
    }
}

/// Focuses a button of a block, wherever the block is after an edit. The canvas keeps its
/// elements in place and gives them to other blocks, so the focus would be left behind.
pub fn focus_block_button(block: BlockId, action: &'static str) {
    let button = format!("[data-pb-block=\"{block}\"] button[data-pb-act");
    focus_first(vec![
        format!("{button}=\"{action}\"]:not([disabled])"),
        // A block that got to the top has no more use for "move up".
        format!("{button}]:not([disabled])"),
    ]);
}

/// Goes from a block to the panel that edits it.
pub fn focus_inspector() {
    focus_first(vec!["[data-pb=\"inspector\"] button".into()]);
}

/// Closes the drawer. If the focus was in it, it goes back to where it came from.
pub fn leave_panel(state: EditorState) {
    let Some(panel) = state.panel.get_untracked() else {
        return;
    };
    let inside = document().active_element().is_some_and(|active| {
        matches!(
            active.closest("[data-pb=palette], [data-pb=inspector]"),
            Ok(Some(_))
        )
    });
    state.close_panel();
    if !inside {
        return;
    }
    match (panel, state.selected.get_untracked()) {
        (Panel::Inspector, Some(block)) => focus_block_button(block, "edit"),
        (Panel::Inspector, None) => focus_first(vec!["[data-pb=\"open-inspector\"]".into()]),
        (Panel::Palette, _) => focus_first(vec!["[data-pb=\"open-palette\"]".into()]),
    }
}

/// Focuses the first of `selectors` that finds something, once the page shows the last
/// change of the state.
fn focus_first(selectors: Vec<String>) {
    #[cfg(feature = "hydrate")]
    request_animation_frame(move || {
        use wasm_bindgen::JsCast;
        for selector in selectors {
            if let Ok(Some(found)) = document().query_selector(&selector)
                && let Ok(found) = found.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = found.focus();
                return;
            }
        }
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = selectors;
}

/// The same button in the item above or below, which is where the item of `button` goes.
/// `None` at the ends of the list, where it stays. Ask before the edit.
pub fn button_of_next_item(ev: &web_sys::MouseEvent, up: bool) -> Option<web_sys::HtmlElement> {
    use wasm_bindgen::JsCast;
    let clicked: web_sys::Element = ev.target()?.dyn_into().ok()?;
    let button = clicked.closest("button").ok()??;
    let item = button.closest("[data-pb-item]").ok()??;
    let index: i64 = item.get_attribute("data-pb-item")?.parse().ok()?;
    let wanted = (index + if up { -1 } else { 1 }).to_string();
    let panel = item.closest("aside").ok()??;
    let depth = |of: &web_sys::Element| {
        let above = std::iter::successors(of.parent_element(), |el| el.parent_element());
        above.take_while(|el| *el != panel).count()
    };

    let all = panel.query_selector_all("[data-pb-item]").ok()?;
    let all: Vec<web_sys::Element> = (0..all.length())
        .filter_map(|i| all.get(i)?.dyn_into().ok())
        .collect();
    let at = all.iter().position(|one| *one == item)?;
    // Items hold lists of their own, which are deeper. The neighbour is the closest one of
    // the same list, and another list starts again at 0.
    let level = depth(&item);
    let same = |one: &&web_sys::Element| depth(one) == level;
    let next = if up {
        all[..at].iter().rev().find(same)?
    } else {
        all[at + 1..].iter().find(same)?
    };
    if next.get_attribute("data-pb-item")? != wanted {
        return None;
    }
    let action = button.get_attribute("data-pb-act")?;
    let button = next
        .query_selector(&format!("[data-pb-act=\"{action}\"]"))
        .ok()??;
    button.dyn_into().ok()
}

/// Focuses `button` once the panel shows the edit.
pub fn focus_later(button: Option<web_sys::HtmlElement>) {
    #[cfg(feature = "hydrate")]
    if let Some(button) = button {
        request_animation_frame(move || {
            let _ = button.focus();
        });
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = button;
}

/// Whether something has the focus. When its element goes away, the body gets it.
#[cfg(feature = "hydrate")]
fn is_somewhere() -> bool {
    document()
        .active_element()
        .is_some_and(|active| active.tag_name() != "BODY")
}

#[cfg(feature = "hydrate")]
fn controls(panel: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    use wasm_bindgen::JsCast;
    let Ok(found) = panel.query_selector_all("button, input, select, textarea") else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|i| found.get(i)?.dyn_into().ok())
        .collect()
}
