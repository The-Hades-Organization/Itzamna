//! Inline text editing.
//!
//! The same `pb_blocks` renders the editor's canvas and the exported page. The
//! difference is the `editable` feature: with it on, [`Text`] becomes a
//! `contenteditable`; without it, a plain text node, and no editing code reaches
//! the published wasm.

use leptos::prelude::*;
use pb_model::BlockId;

/// A finished text edit, ready to be applied to the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEdit {
    pub block: BlockId,
    /// Path of the field, in the format `BlockProps::set_text` accepts.
    pub path: String,
    pub value: String,
}

/// Provided by the editor through context. Absent in the exported page.
#[derive(Clone, Copy)]
pub struct EditContext {
    pub on_commit: Callback<TextEdit>,
}

/// A piece of text of a block.
///
/// Always renders an inline node; the typography lives in the parent element, so
/// the same component serves an `<h1>` and a `<p>`.
#[component]
pub fn Text(
    block: BlockId,
    #[prop(into)] path: String,
    #[prop(into)] value: String,
) -> impl IntoView {
    #[cfg(not(feature = "editable"))]
    {
        let _ = (block, path);
        value.into_any()
    }

    #[cfg(feature = "editable")]
    {
        editable_span(block, path, value)
    }
}

#[cfg(feature = "editable")]
fn editable_span(block: BlockId, path: String, value: String) -> AnyView {
    use wasm_bindgen::JsCast;

    let Some(ctx) = use_context::<EditContext>() else {
        // Feature on but no editor around: render as plain text.
        return value.into_any();
    };

    /// Reads the current text of an event target.
    fn current_text(
        target: Option<web_sys::EventTarget>,
    ) -> Option<(web_sys::HtmlElement, String)> {
        let el = target?.dyn_into::<web_sys::HtmlElement>().ok()?;
        let text = el.text_content().unwrap_or_default();
        Some((el, text))
    }

    let original = value.clone();

    // The commit happens on blur, never on each keystroke. Writing to the document
    // while typing would re-render the block and destroy the caret; the
    // `contenteditable` is the source of truth while it has focus.
    let on_blur = {
        let original = original.clone();
        let path = path.clone();
        move |ev: web_sys::FocusEvent| {
            let Some((_, text)) = current_text(ev.target()) else {
                return;
            };
            if text != original {
                ctx.on_commit.run(TextEdit {
                    block,
                    path: path.clone(),
                    value: text,
                });
            }
        }
    };

    let on_keydown = {
        let original = original.clone();
        move |ev: web_sys::KeyboardEvent| match ev.key().as_str() {
            // Enter confirms instead of inserting a line break: each field is one line
            // of text, and paragraphs are separate fields.
            "Enter" => {
                ev.prevent_default();
                if let Some((el, _)) = current_text(ev.target()) {
                    let _ = el.blur();
                }
            }
            "Escape" => {
                ev.prevent_default();
                if let Some((el, _)) = current_text(ev.target()) {
                    // Restore before leaving: the blur handler compares with the
                    // original value and, both being equal, commits nothing.
                    el.set_text_content(Some(&original));
                    let _ = el.blur();
                }
            }
            _ => {}
        }
    };

    view! {
        <span
            class="pb-editable"
            contenteditable="plaintext-only"
            spellcheck="false"
            data-pb-path=path
            on:blur=on_blur
            on:keydown=on_keydown
        >
            {value}
        </span>
    }
    .into_any()
}
