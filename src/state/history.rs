use std::collections::VecDeque;

use pb_model::{Document, Theme};

/// How many steps to keep. Fifty covers a whole editing session without letting
/// memory grow unbounded.
const CAP: usize = 50;

/// Undo/redo history made of snapshots of the whole document.
///
/// Landing page documents have dozens of blocks, not thousands, so one clone per
/// edit is cheap enough to do without a system of reversible commands, and no
/// command can forget how to undo itself.
#[derive(Debug, Default)]
pub struct History {
    past: VecDeque<Document>,
    future: Vec<Document>,
    /// The theme slider the most recent step belongs to, if any. See [`slider_edit`].
    last_slider: Option<Slider>,
}

/// The theme values edited with a slider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slider {
    Lightness,
    Chroma,
    Hue,
    NeutralHue,
    Radius,
}

/// Which slider explains the whole difference between two documents, or `None`
/// if anything else changed as well.
fn slider_edit(before: &Document, after: &Document) -> Option<Slider> {
    let (b, a) = (before.theme, after.theme);
    let candidates = [
        (
            Slider::Lightness,
            Theme {
                primary: pb_model::Oklch {
                    l: a.primary.l,
                    ..b.primary
                },
                ..b
            },
        ),
        (
            Slider::Chroma,
            Theme {
                primary: pb_model::Oklch {
                    c: a.primary.c,
                    ..b.primary
                },
                ..b
            },
        ),
        (
            Slider::Hue,
            Theme {
                primary: pb_model::Oklch {
                    h: a.primary.h,
                    ..b.primary
                },
                ..b
            },
        ),
        (
            Slider::NeutralHue,
            Theme {
                neutral_hue: a.neutral_hue,
                ..b
            },
        ),
        (
            Slider::Radius,
            Theme {
                radius_rem: a.radius_rem,
                ..b
            },
        ),
    ];
    let slider = candidates.into_iter().find(|(_, theme)| *theme == a)?.0;
    (a != b && before.name == after.name && before.blocks == after.blocks).then_some(slider)
}

impl History {
    /// Records the state that preceded an edit.
    ///
    /// Dragging a slider produces one edit per pixel. Those are folded into a
    /// single step, otherwise one drag would evict everything else from the
    /// history and undoing it would take dozens of presses.
    pub fn record(&mut self, before: Document, after: &Document) {
        // A new edit invalidates the redo path.
        self.future.clear();

        let slider = slider_edit(&before, after);
        let same_drag = slider.is_some() && slider == self.last_slider;
        self.last_slider = slider;
        if same_drag {
            return;
        }

        if self.past.len() == CAP {
            self.past.pop_front();
        }
        self.past.push_back(before);
    }

    /// Swaps `current` for the previous state. Returns whether there was one.
    pub fn undo(&mut self, current: &mut Document) -> bool {
        self.last_slider = None;
        let Some(previous) = self.past.pop_back() else {
            return false;
        };
        self.future.push(std::mem::replace(current, previous));
        true
    }

    /// Swaps `current` for the next state. Returns whether there was one.
    pub fn redo(&mut self, current: &mut Document) -> bool {
        self.last_slider = None;
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past.push_back(std::mem::replace(current, next));
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Empties the history. Used when switching pages: undo must not cross
    /// documents.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(h: &mut History, doc: &mut Document, f: impl FnOnce(&mut Document)) {
        let before = doc.clone();
        f(doc);
        h.record(before, doc);
    }

    #[test]
    fn undo_and_redo_restore_each_state() {
        let mut h = History::default();
        let mut doc = Document::blank("a");
        edit(&mut h, &mut doc, |d| d.name = "b".into());
        edit(&mut h, &mut doc, |d| d.name = "c".into());

        assert!(h.undo(&mut doc));
        assert_eq!(doc.name, "b");
        assert!(h.undo(&mut doc));
        assert_eq!(doc.name, "a");
        assert!(!h.undo(&mut doc));
        assert_eq!(doc.name, "a");

        assert!(h.redo(&mut doc));
        assert!(h.redo(&mut doc));
        assert_eq!(doc.name, "c");
        assert!(!h.redo(&mut doc));
    }

    #[test]
    fn a_slider_drag_is_a_single_step() {
        let mut h = History::default();
        let mut doc = Document::blank("a");
        let original = doc.theme;
        edit(&mut h, &mut doc, |d| d.name = "b".into());
        for i in 0..200 {
            edit(&mut h, &mut doc, |d| d.theme.primary.h = i as f32);
        }

        h.undo(&mut doc);
        assert_eq!(doc.theme, original);
        assert_eq!(doc.name, "b");
        // The rename that came before the drag is still reachable.
        h.undo(&mut doc);
        assert_eq!(doc.name, "a");
    }

    #[test]
    fn different_sliders_are_separate_steps() {
        let mut h = History::default();
        let mut doc = Document::blank("a");
        edit(&mut h, &mut doc, |d| d.theme.primary.h = 10.0);
        edit(&mut h, &mut doc, |d| d.theme.radius_rem = 1.0);

        h.undo(&mut doc);
        assert_eq!(doc.theme.primary.h, 10.0);
        assert!(h.can_undo());
    }

    #[test]
    fn a_drag_after_undo_starts_a_new_step() {
        let mut h = History::default();
        let mut doc = Document::blank("a");
        edit(&mut h, &mut doc, |d| d.theme.radius_rem = 1.0);
        h.undo(&mut doc);
        edit(&mut h, &mut doc, |d| d.theme.radius_rem = 2.0);
        assert!(h.can_undo());
        assert!(!h.can_redo());
    }

    #[test]
    fn history_is_capped() {
        let mut h = History::default();
        let mut doc = Document::blank("0");
        for i in 1..=CAP + 10 {
            edit(&mut h, &mut doc, |d| d.name = i.to_string());
        }
        while h.undo(&mut doc) {}
        assert_eq!(doc.name, "10");
    }
}
