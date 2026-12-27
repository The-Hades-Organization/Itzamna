use leptos::prelude::*;
use pb_model::{BlockId, BlockKind, BlockProps, Document};

use super::autosave::Autosave;
use super::history::History;
use crate::api::account::Viewer;
use crate::api::documents::{OpenDocument, Uploads};
use crate::api::{ApiError, SignInProblem};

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

/// What the inspector shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Block,
    Theme,
}

/// Autosave status. `Saved` means that the server has every edit, including those
/// made to a page that is no longer the open one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveState {
    Saved,
    /// The open page is a starter nobody edited, so there is nothing to save.
    Draft,
    /// Nobody is signed in, and every edit is in the browser.
    Kept,
    Pending,
    Saving,
    /// `kept` says whether the edits are at least in the browser.
    Failed {
        error: ApiError,
        kept: bool,
    },
}

impl SaveState {
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Failed { .. })
    }

    /// Whether closing the tab now loses no edit.
    pub fn is_safe_to_leave(&self) -> bool {
        matches!(
            self,
            Self::Saved | Self::Draft | Self::Kept | Self::Failed { kept: true, .. }
        )
    }
}

/// Something the person asked for that did not work, shown until the next try.
/// Failed saves are not here: they are part of [`SaveState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    OpenPage(ApiError),
    DeletePage(ApiError),
    Export(ApiError),
    Upload(ApiError),
    /// The block changed while its image was on the way.
    ImageNotPlaced,
    SignIn(SignInProblem),
    Account(ApiError),
    /// Work kept in the browser could not go to the account.
    Recover(ApiError),
}

/// An image on its way to a block.
#[derive(Clone)]
struct Uploading {
    id: u32,
    block: BlockId,
    /// Which of the image fields of the panel it is for.
    field: usize,
    target: (u32, Option<BlockProps>),
}

/// The whole editor state, shared through context.
#[derive(Clone, Copy)]
pub struct EditorState {
    /// Who is editing. Does not change while the page is open: signing in and out
    /// load it again.
    pub viewer: StoredValue<Viewer>,
    pub uploads: StoredValue<Uploads>,
    /// Images on the way, each with the block it is for as it was then.
    uploading: StoredValue<Vec<Uploading>>,
    /// What the next upload is called.
    next_upload: StoredValue<u32>,
    /// Counts the pages opened. Blocks of different pages can have the same id.
    opened: StoredValue<u32>,
    /// Database id of the open document, or a provisional one while it is a draft.
    pub doc_id: RwSignal<String>,
    pub save_state: RwSignal<SaveState>,
    pub failure: RwSignal<Option<Failure>>,
    /// Counts the changes to the list of pages, for what shows it.
    pub list_changes: RwSignal<u32>,
    pub doc: RwSignal<Document>,
    pub selected: RwSignal<Option<BlockId>>,
    pub viewport: RwSignal<Viewport>,
    /// Drawer open on a narrow screen. See [`Panel`].
    pub panel: RwSignal<Option<Panel>>,
    pub tab: RwSignal<Tab>,
    /// Whether the strip with the account is showing.
    pub account_open: RwSignal<bool>,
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
    pub fn new(page: OpenDocument, viewer: Viewer, uploads: Uploads) -> Self {
        let state = Self {
            viewer: StoredValue::new(viewer),
            uploads: StoredValue::new(uploads),
            uploading: StoredValue::new(Vec::new()),
            next_upload: StoredValue::new(0),
            opened: StoredValue::new(0),
            doc_id: RwSignal::new(String::new()),
            save_state: RwSignal::new(SaveState::Saved),
            failure: RwSignal::new(None),
            list_changes: RwSignal::new(0),
            doc: RwSignal::new(Document::blank("")),
            selected: RwSignal::new(None),
            viewport: RwSignal::new(Viewport::Desktop),
            panel: RwSignal::new(None),
            tab: RwSignal::new(Tab::Block),
            account_open: RwSignal::new(false),
            drop_index: RwSignal::new(None),
            drag: RwSignal::new(None),
            history: RwSignal::new(History::default()),
            autosave: Autosave::new(),
        };
        state.open(page);
        state
    }

    /// Whether nothing was edited since the page was opened.
    pub fn is_untouched(&self) -> bool {
        self.autosave.is_empty() && !self.history.with_untracked(|h| h.can_undo())
    }

    /// Id of the account the editor was loaded for.
    pub fn account_id(&self) -> Option<String> {
        self.viewer.with_value(|v| match v {
            Viewer::Account(account) => Some(account.id.clone()),
            Viewer::Guest | Viewer::Everybody => None,
        })
    }

    /// A block as it is now, to tell later whether an answer that took a while can still
    /// be applied to it.
    fn edit_target(&self, id: BlockId) -> (u32, Option<BlockProps>) {
        let props = self
            .doc
            .with_untracked(|doc| doc.get(id).map(|block| block.props.clone()));
        (self.opened.get_value(), props)
    }

    /// Marks an image on its way to `block`, and returns what to call [`Self::uploaded`] with.
    /// Takes the place of another that was on its way to the same field.
    pub fn uploading(&self, block: BlockId, field: usize) -> u32 {
        let target = self.edit_target(block);
        let id = self.next_upload.get_value();
        self.next_upload.set_value(id.wrapping_add(1));
        self.uploading.update_value(|all| {
            all.retain(|one| (one.block, one.field, &one.target) != (block, field, &target));
            all.push(Uploading {
                id,
                block,
                field,
                target,
            });
        });
        id
    }

    /// Calls `place` when the image arrived. False when it has nowhere to go any more. An
    /// image whose place another one took is ignored.
    ///
    /// The field of an image is found by its position in the block, so it is only the same
    /// one while the block is. Another image that was placed in the meantime moves nothing.
    pub fn uploaded(&self, id: u32, place: Option<impl FnOnce()>) -> bool {
        let mut all = self.uploading.get_value();
        let Some(at) = all.iter().position(|one| one.id == id) else {
            return true;
        };
        let done = all.remove(at);
        let fits = self.edit_target(done.block) == done.target;
        let placed = fits && place.is_some();
        if let Some(place) = place.filter(|_| fits) {
            place();
            let now = self.edit_target(done.block);
            for one in &mut all {
                if one.block == done.block && one.target == done.target {
                    one.target = now.clone();
                }
            }
        }
        self.uploading.set_value(all);
        placed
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
    pub fn open(&self, page: OpenDocument) {
        let OpenDocument {
            id,
            doc,
            updated_at,
        } = page;
        let is_draft = updated_at.is_empty();
        if !is_draft {
            self.autosave.set_version(id.clone(), updated_at);
        }
        self.opened.update_value(|n| *n += 1);
        self.history.update(|h| h.clear());
        self.selected.set(None);
        self.drop_index.set(None);
        self.drag.set(None);
        self.doc_id.set(id);
        self.doc.set(doc);
        if !self.autosave.is_empty() {
            self.save_now();
        } else if is_draft {
            self.save_state.set(SaveState::Draft);
        } else {
            self.save_state.set(SaveState::Saved);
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

    fn state(doc: Document) -> EditorState {
        let page = OpenDocument {
            id: "id".into(),
            doc,
            updated_at: "1".into(),
        };
        EditorState::new(page, Viewer::Everybody, Uploads::Off)
    }

    #[test]
    fn an_edit_that_changes_nothing_is_not_recorded() {
        let owner = Owner::new();
        owner.set();
        let state = state(Document::starter());
        let first = state.doc.with_untracked(|d| d.blocks[0].id);

        state.edit(|doc| doc.move_to(first, 0));
        assert!(!state.history.with_untracked(|h| h.can_undo()));

        state.edit(|doc| doc.name = "renamed".into());
        assert!(state.history.with_untracked(|h| h.can_undo()));
    }

    #[test]
    fn a_block_is_another_one_after_an_edit_or_in_another_page() {
        let owner = Owner::new();
        owner.set();
        let state = state(Document::starter());
        let id = state.doc.with_untracked(|d| d.blocks[1].id);
        let before = state.edit_target(id);
        state.edit(|doc| doc.name = "renamed".into());
        assert!(state.edit_target(id) == before);
        state.edit(|doc| {
            let props = &mut doc.get_mut(id).unwrap().props;
            props.set_text("title", "other".into());
        });
        assert!(state.edit_target(id) != before);

        state.undo();
        assert!(state.edit_target(id) == before);
        state.open(OpenDocument {
            id: "another".into(),
            doc: Document::starter(),
            updated_at: "1".into(),
        });
        assert!(state.edit_target(id) != before);
    }

    #[test]
    fn images_sent_together_are_all_placed() {
        let owner = Owner::new();
        owner.set();
        let state = state(Document::starter());
        let id = state.doc.with_untracked(|d| d.blocks[1].id);
        let write = |path: &'static str, text: &'static str| {
            move || {
                state.edit(|doc| {
                    let props = &mut doc.get_mut(id).unwrap().props;
                    props.set_text(path, text.into());
                });
            }
        };

        let (first, second, third) = (
            state.uploading(id, 0),
            state.uploading(id, 1),
            state.uploading(id, 2),
        );
        assert!(state.uploaded(second, Some(write("title", "second"))));
        assert!(!state.uploaded(third, None::<fn()>), "it failed");
        assert!(state.uploaded(first, Some(write("subtitle", "first"))));

        // The last one sent to a field is the one that stays, in whatever order they arrive.
        let (old, new) = (state.uploading(id, 0), state.uploading(id, 0));
        assert!(state.uploaded(new, Some(write("title", "new"))));
        assert!(state.uploaded(old, Some(write("title", "old"))));
        let title = state.doc.with_untracked(|d| d.blocks[1].props.clone());
        write("title", "new")();
        assert!(state.doc.with_untracked(|d| d.blocks[1].props == title));

        // Anything else that changed the block may have moved the field.
        let late = state.uploading(id, 0);
        write("title", "typed")();
        assert!(!state.uploaded(late, Some(write("title", "late"))));
        let title = state.doc.with_untracked(|d| d.blocks[1].props.clone());
        write("title", "typed")();
        assert!(state.doc.with_untracked(|d| d.blocks[1].props == title));
        assert!(state.uploading.with_value(Vec::is_empty));

        // One that was replaced is not taken for another that started later.
        let old = state.uploading(id, 0);
        let new = state.uploading(id, 0);
        assert!(state.uploaded(new, Some(write("title", "new"))));
        let other = state.uploading(id, 1);
        assert!(state.uploaded(old, Some(write("title", "old"))));
        assert!(state.uploading.with_value(|all| all.len() == 1));
        assert!(state.uploaded(other, Some(write("subtitle", "other"))));
        assert!(state.uploading.with_value(Vec::is_empty));
    }

    #[test]
    fn undoing_an_insertion_clears_the_selection() {
        let owner = Owner::new();
        owner.set();
        let state = state(Document::blank("page"));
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
