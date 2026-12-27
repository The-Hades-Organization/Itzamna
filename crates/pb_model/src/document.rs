use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::blocks::{BlockKind, BlockProps};
use crate::format::{FORMAT, ReadError, upgrade};
use crate::ids::BlockId;
use crate::locale::Locale;
use crate::starter;
use crate::theme::Theme;

/// A block placed in the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockInstance {
    pub id: BlockId,
    pub props: BlockProps,
}

/// A landing page.
///
/// The document carries no persistence id: the database row is what has one. That
/// keeps the model usable offline and in wasm without generating UUIDs on the
/// client.
///
/// Reading one, by any means, upgrades older formats and refuses newer ones: see
/// [`FORMAT`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Value")]
pub struct Document {
    /// Always [`FORMAT`]. It is a field so that it is written with the page.
    format: u32,
    pub name: String,
    /// Language the page is written in; it becomes the `lang` of the exported
    /// HTML. Independent from the language of the editor's interface.
    pub lang: Locale,
    pub theme: Theme,
    pub blocks: Vec<BlockInstance>,
    /// Next free id. Serialized so that ids are not recycled across sessions.
    next_id: u64,
}

/// The fields of a [`Document`] in the current format.
#[derive(Deserialize)]
struct Fields {
    name: String,
    lang: Locale,
    theme: Theme,
    blocks: Vec<BlockInstance>,
    next_id: u64,
}

impl TryFrom<Value> for Document {
    type Error = ReadError;

    fn try_from(mut page: Value) -> Result<Self, ReadError> {
        upgrade(&mut page)?;
        let Fields {
            name,
            lang,
            theme,
            blocks,
            next_id,
        } = serde_json::from_value(page).map_err(|e| ReadError::Invalid(e.to_string()))?;
        Ok(Self {
            format: FORMAT,
            name,
            lang,
            theme,
            blocks,
            next_id,
        })
    }
}

impl Default for Document {
    fn default() -> Self {
        Self::blank("New page")
    }
}

impl Document {
    /// Reads a page saved by this version or an older one.
    pub fn from_json(json: &[u8]) -> Result<Self, ReadError> {
        serde_json::from_slice::<Value>(json)
            .map_err(|e| ReadError::Invalid(e.to_string()))?
            .try_into()
    }

    pub fn blank(name: &str) -> Self {
        Self {
            format: FORMAT,
            name: name.to_string(),
            lang: Locale::default(),
            theme: Theme::default(),
            blocks: Vec::new(),
            next_id: 1,
        }
    }

    /// [`Document::starter_in`] in the default language.
    pub fn starter() -> Self {
        Self::starter_in(Locale::default())
    }

    /// Initial document: a complete landing page, so that the editor never opens
    /// on an empty screen with no context.
    pub fn starter_in(locale: Locale) -> Self {
        let mut doc = Self::blank(starter::page_name(locale));
        doc.lang = locale;
        for kind in [
            BlockKind::Navbar,
            BlockKind::Hero,
            BlockKind::Features,
            BlockKind::Checklist,
            BlockKind::Stats,
            BlockKind::Faq,
            BlockKind::Cta,
            BlockKind::Footer,
        ] {
            doc.push(kind.default_props_in(locale));
        }
        doc
    }

    fn alloc_id(&mut self) -> BlockId {
        let id = BlockId(self.next_id);
        self.next_id += 1;
        id
    }

    pub fn push(&mut self, props: BlockProps) -> BlockId {
        let index = self.blocks.len();
        self.insert(index, props)
    }

    /// Inserts a block at `index`, saturating at the end of the list.
    pub fn insert(&mut self, index: usize, props: BlockProps) -> BlockId {
        let id = self.alloc_id();
        let index = index.min(self.blocks.len());
        self.blocks.insert(index, BlockInstance { id, props });
        id
    }

    pub fn index_of(&self, id: BlockId) -> Option<usize> {
        self.blocks.iter().position(|b| b.id == id)
    }

    pub fn get(&self, id: BlockId) -> Option<&BlockInstance> {
        self.blocks.iter().find(|b| b.id == id)
    }

    pub fn get_mut(&mut self, id: BlockId) -> Option<&mut BlockInstance> {
        self.blocks.iter_mut().find(|b| b.id == id)
    }

    pub fn remove(&mut self, id: BlockId) -> Option<BlockInstance> {
        self.index_of(id).map(|i| self.blocks.remove(i))
    }

    pub fn duplicate(&mut self, id: BlockId) -> Option<BlockId> {
        let index = self.index_of(id)?;
        let props = self.blocks[index].props.clone();
        Some(self.insert(index + 1, props))
    }

    /// Moves a block to the insertion position `target`.
    ///
    /// `target` is interpreted against the *current state* of the list — which is
    /// what drag and drop computes from the screen geometry — so it has to be
    /// corrected after the removal when the block came from before the target.
    pub fn move_to(&mut self, id: BlockId, target: usize) {
        let Some(from) = self.index_of(id) else {
            return;
        };
        let target = target.min(self.blocks.len());
        let adjusted = if target > from { target - 1 } else { target };
        if adjusted == from {
            return;
        }
        let block = self.blocks.remove(from);
        self.blocks.insert(adjusted, block);
    }

    /// Moves a block one position up or down.
    ///
    /// This is the accessible (keyboard) path and the fallback for touch, where
    /// HTML5 drag and drop does not work.
    pub fn nudge(&mut self, id: BlockId, delta: isize) {
        let Some(from) = self.index_of(id) else {
            return;
        };
        let to = from as isize + delta;
        if to < 0 || to as usize >= self.blocks.len() {
            return;
        }
        let block = self.blocks.remove(from);
        self.blocks.insert(to as usize, block);
    }
}
