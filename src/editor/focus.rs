//! Keeps the keyboard where it was when an edit rebuilds the element that has the focus.
//!
//! The panel and the canvas are made again after each edit. Without this, the focus would
//! go back to the start of the page, and whoever uses the keyboard would start over.

use leptos::html::Div;
use leptos::prelude::*;
use pb_model::BlockId;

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

/// Focuses the same button of a block again, after the canvas was rebuilt.
pub fn focus_block_button(block: BlockId, action: &'static str) {
    #[cfg(feature = "hydrate")]
    request_animation_frame(move || {
        use wasm_bindgen::JsCast;
        if is_somewhere() {
            return;
        }
        let block = format!("[data-pb-block=\"{block}\"] button[data-pb-act");
        // A block that got to the top has no more use for "move up".
        for button in [
            format!("{block}=\"{action}\"]:not([disabled])"),
            format!("{block}]:not([disabled])"),
        ] {
            if let Ok(Some(button)) = document().query_selector(&button)
                && let Ok(button) = button.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = button.focus();
                return;
            }
        }
    });
    #[cfg(not(feature = "hydrate"))]
    let _ = (block, action);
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
