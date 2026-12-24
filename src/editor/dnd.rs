//! Drag mechanics of the canvas.
//!
//! A drag never moves the DOM: it resolves an *insertion index* from the screen
//! geometry, and the rest is a mutation of the document, which Leptos renders
//! again. Touching the nodes directly — as rust-ui's drag-and-drop component
//! does — would fight the reactive system, which considers those nodes its own.

use leptos::prelude::*;
use pb_model::Locale;
use wasm_bindgen::JsCast;

use crate::state::{DragPayload, EditorState};

/// Attribute that marks a child of the canvas as a positionable block.
pub const BLOCK_ATTR: &str = "data-pb-block";

/// Where in the list the block would land, given the cursor's Y.
///
/// Walks the marked children and returns the index of the first one whose middle
/// is below the cursor; if none is, the destination is the end of the list.
pub fn insertion_index(container: &web_sys::Element, client_y: f64) -> usize {
    let children = container.children();
    let mut index = 0usize;

    for i in 0..children.length() {
        let Some(child) = children.item(i) else {
            continue;
        };
        if !child.has_attribute(BLOCK_ATTR) {
            continue;
        }
        let rect = child.get_bounding_client_rect();
        if client_y < rect.top() + rect.height() / 2.0 {
            return index;
        }
        index += 1;
    }

    index
}

/// Starts a drag, recording the payload in the state.
///
/// `set_data` is mandatory even though it is unused: without it Firefox does not
/// start the drag. The value itself is irrelevant — the signal is what carries
/// the information.
pub fn start_drag(state: EditorState, ev: &web_sys::DragEvent, payload: DragPayload) {
    if let Some(dt) = ev.data_transfer() {
        let _ = dt.set_data("text/plain", "pb");
        dt.set_effect_allowed("move");
    }
    state.drag.set(Some(payload));
}

pub fn end_drag(state: EditorState) {
    state.drag.set(None);
    state.drop_index.set(None);
}

/// Handles `dragover` on the canvas: marks the insertion position.
pub fn over_canvas(state: EditorState, ev: &web_sys::DragEvent) {
    if state.drag.get_untracked().is_none() {
        return;
    }
    // Without `prevent_default` the browser refuses the drop.
    ev.prevent_default();
    if let Some(dt) = ev.data_transfer() {
        dt.set_drop_effect("move");
    }

    let Some(container) = current_target_element(ev) else {
        return;
    };
    let index = insertion_index(&container, f64::from(ev.client_y()));
    if state.drop_index.get_untracked() != Some(index) {
        state.drop_index.set(Some(index));
    }
}

/// Is the cursor really leaving the canvas?
///
/// `dragleave` bubbles from the children, so moving the cursor from one block to
/// its neighbor fires the event on the container. Clearing the indicator in those
/// cases would make it flicker on every block crossed.
pub fn leave_canvas(state: EditorState, ev: &web_sys::DragEvent) {
    let Some(container) = current_target_element(ev) else {
        return;
    };
    let still_inside = ev
        .related_target()
        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
        .is_some_and(|node| container.contains(Some(&node)));

    if !still_inside {
        state.drop_index.set(None);
    }
}

/// Handles `drop` on the canvas: applies the mutation to the document.
///
/// `locale` is the language a new block is born in.
pub fn drop_on_canvas(state: EditorState, locale: Locale, ev: &web_sys::DragEvent) {
    ev.prevent_default();
    let Some(payload) = state.drag.get_untracked() else {
        return;
    };

    // Prefers the index the indicator showed. Recomputing it here from the cursor
    // may disagree with what the user saw — the pointer only has to move between
    // the last `dragover` and the `drop` for the block to land somewhere other
    // than where the blue line promised.
    let index = state.drop_index.get_untracked().or_else(|| {
        current_target_element(ev).map(|c| insertion_index(&c, f64::from(ev.client_y())))
    });
    let Some(index) = index else {
        end_drag(state);
        return;
    };

    match payload {
        DragPayload::New(kind) => {
            let mut new_id = None;
            state.edit(|doc| new_id = Some(doc.insert(index, kind.default_props_in(locale))));
            if let Some(id) = new_id {
                state.select(id);
            }
        }
        DragPayload::Move(id) => {
            state.edit(|doc| doc.move_to(id, index));
            state.select(id);
        }
    }

    end_drag(state);
}

fn current_target_element(ev: &web_sys::DragEvent) -> Option<web_sys::Element> {
    ev.current_target()?.dyn_into::<web_sys::Element>().ok()
}
