use leptos::prelude::*;
use pb_model::{BlockId, BlockKind, Document};

use super::autosave::Autosave;
use super::history::History;

/// Preview width of the canvas.
///
/// Blocks use container queries, so shrinking the canvas already reflows the
/// content: no iframe or viewport simulation is needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Viewport {
    Desktop,
    Tablet,
    Mobile,
}

impl Viewport {
    pub fn width(self) -> Option<u32> {
        match self {
            Self::Desktop => None,
            Self::Tablet => Some(768),
            Self::Mobile => Some(390),
        }
    }

    pub const ALL: [Self; 3] = [Self::Desktop, Self::Tablet, Self::Mobile];
}

/// Which side panel is open.
///
/// Only matters on narrow screens, where the palette and the inspector become
/// overlay drawers. From `lg` up both columns are always visible and the CSS
/// ignores this signal, so any code can write to it without first checking the
/// screen size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Palette,
    Inspector,
}

/// Autosave status. `Saved` means that the server has every edit, including those
/// made to a page that is no longer the open one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveState {
    Saved,
    Pending,
    Saving,
    Failed(String),
}

impl SaveState {
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Failed(_))
    }
}

/// The whole editor state, shared through context.
#[derive(Clone, Copy)]
pub struct EditorState {
    /// Database id of the open document.
    pub doc_id: RwSignal<String>,
    pub save_state: RwSignal<SaveState>,
    pub doc: RwSignal<Document>,
    pub selected: RwSignal<Option<BlockId>>,
    pub viewport: RwSignal<Viewport>,
    /// Drawer open on a narrow screen. See [`Panel`].
    pub panel: RwSignal<Option<Panel>>,
    /// Insertion position under the cursor during a drag, `None` otherwise.
    pub drop_index: RwSignal<Option<usize>>,
    /// What is being dragged, `None` outside a drag.
    ///
    /// The payload lives here and not in `dataTransfer` because during `dragover`
    /// the browser is in protected mode and `getData` returns an empty string;
    /// only the list of *types* is readable. The drag never leaves this page, so
    /// a signal is simpler and more reliable.
    pub drag: RwSignal<Option<DragPayload>>,
    history: RwSignal<History>,
    pub(super) autosave: Autosave,
}

impl EditorState {
    pub fn new(id: String, doc: Document) -> Self {
        Self {
            doc_id: RwSignal::new(id),
            save_state: RwSignal::new(SaveState::Saved),
            doc: RwSignal::new(doc),
            selected: RwSignal::new(None),
            viewport: RwSignal::new(Viewport::Desktop),
            panel: RwSignal::new(None),
            drop_index: RwSignal::new(None),
            drag: RwSignal::new(None),
            history: RwSignal::new(History::default()),
            autosave: Autosave::new(),
        }
    }

    /// Opens the drawer, or closes it if it was the open one.
    pub fn toggle_panel(&self, panel: Panel) {
        self.panel.update(|open| {
            *open = if *open == Some(panel) {
                None
            } else {
                Some(panel)
            };
        });
    }

    pub fn close_panel(&self) {
        self.panel.set(None);
    }

    /// Applies a change to the document, recording the previous state.
    ///
    /// Every edit goes through here; nothing else writes to `doc`, otherwise the
    /// history would have gaps. An edit that changes nothing (moving a block to
    /// where it already is, say) notifies nobody: it would cost a full canvas
    /// render, an autosave and an undo step that appears to do nothing.
    pub fn edit(&self, f: impl FnOnce(&mut Document)) {
        let before = self.doc.get_untracked();
        let mut changed = false;
        self.doc.maybe_update(|doc| {
            f(doc);
            changed = *doc != before;
            if changed {
                self.history.update(|h| h.record(before, doc));
            }
            changed
        });
        if changed {
            self.save_later();
        }
    }

    pub fn undo(&self) {
        self.travel(History::undo);
    }

    pub fn redo(&self) {
        self.travel(History::redo);
    }

    fn travel(&self, step: impl FnOnce(&mut History, &mut Document) -> bool) {
        let mut moved = false;
        self.doc.maybe_update(|doc| {
            self.history.maybe_update(|h| {
                moved = step(h, doc);
                moved
            });
            moved
        });
        if moved {
            self.prune_selection();
            self.save_later();
        }
    }

    pub fn can_undo(&self) -> bool {
        self.history.with(|h| h.can_undo())
    }

    pub fn can_redo(&self) -> bool {
        self.history.with(|h| h.can_redo())
    }

    /// Clears the selection if the selected block no longer exists, which happens
    /// when the insertion of a block is undone.
    fn prune_selection(&self) {
        let still_there = self
            .selected
            .get_untracked()
            .is_some_and(|id| self.doc.with_untracked(|d| d.get(id).is_some()));
        if !still_there {
            self.selected.set(None);
        }
    }

    pub fn select(&self, id: BlockId) {
        self.selected.set(Some(id));
    }

    pub fn is_selected(&self, id: BlockId) -> bool {
        self.selected.get() == Some(id)
    }

    /// Switches the open document.
    ///
    /// Clears the history too: an undo that crossed pages would restore the
    /// blocks of one document inside another. Edits of the previous page that are
    /// still waiting to be saved are sent right away.
    pub fn open(&self, id: String, doc: Document) {
        self.history.update(|h| h.clear());
        self.selected.set(None);
        self.drop_index.set(None);
        self.drag.set(None);
        self.doc_id.set(id);
        self.doc.set(doc);
        if !self.autosave.is_empty() {
            self.save_now();
        }
    }
}

/// What a drag is carrying.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPayload {
    /// A new block, coming from the palette.
    New(BlockKind),
    /// An existing block being reordered.
    Move(BlockId),
}

/// Gets the editor state from context.
///
/// Panics when called outside the editor tree, which can only be a programming
/// error.
pub fn use_editor() -> EditorState {
    use_context::<EditorState>().expect("EditorState was not provided by the editor tree")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edit_that_changes_nothing_is_not_recorded() {
        let owner = Owner::new();
        owner.set();
        let state = EditorState::new("id".into(), Document::starter());
        let first = state.doc.with_untracked(|d| d.blocks[0].id);

        state.edit(|doc| doc.move_to(first, 0));
        assert!(!state.history.with_untracked(|h| h.can_undo()));

        state.edit(|doc| doc.name = "renamed".into());
        assert!(state.history.with_untracked(|h| h.can_undo()));
    }

    #[test]
    fn undoing_an_insertion_clears_the_selection() {
        let owner = Owner::new();
        owner.set();
        let state = EditorState::new("id".into(), Document::blank("page"));
        state.edit(|doc| {
            doc.push(BlockKind::Hero.default_props());
        });
        state.select(state.doc.with_untracked(|d| d.blocks[0].id));

        state.undo();
        assert!(state.doc.with_untracked(|d| d.blocks.is_empty()));
        assert_eq!(state.selected.get_untracked(), None);

        state.redo();
        assert_eq!(state.doc.with_untracked(|d| d.blocks.len()), 1);
    }
}
