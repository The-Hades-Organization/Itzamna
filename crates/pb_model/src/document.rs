use serde::{Deserialize, Serialize};

use crate::blocks::{BlockKind, BlockProps};
use crate::ids::BlockId;
use crate::theme::Theme;

/// Um bloco posicionado no documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockInstance {
    pub id: BlockId,
    pub props: BlockProps,
}

/// Uma landing page.
///
/// O documento nao carrega id de persistencia: quem tem id e' a linha no banco.
/// Isso mantem o modelo utilizavel offline e no wasm sem depender de geracao de
/// UUID no cliente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub name: String,
    pub theme: Theme,
    pub blocks: Vec<BlockInstance>,
    /// Proximo id livre. Serializado para que ids nao sejam reciclados entre sessoes.
    next_id: u64,
}

impl Default for Document {
    fn default() -> Self {
        Self::blank("Nova página")
    }
}

impl Document {
    pub fn blank(name: &str) -> Self {
        Self {
            name: name.to_string(),
            theme: Theme::default(),
            blocks: Vec::new(),
            next_id: 1,
        }
    }

    /// Documento inicial: uma landing page completa, para que o editor nunca abra
    /// numa tela vazia sem contexto.
    pub fn starter() -> Self {
        let mut doc = Self::blank("Minha landing page");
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
            doc.push(kind.default_props());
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

    /// Insere um bloco em `index`, saturando no fim da lista.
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

    /// Move um bloco para a posicao de insercao `target`.
    ///
    /// `target` e' interpretado no *estado atual* da lista — que e' o que o
    /// drag-and-drop calcula a partir da geometria da tela — e por isso precisa
    /// ser corrigido depois da remocao quando o bloco vinha de antes do alvo.
    pub fn move_to(&mut self, id: BlockId, target: usize) {
        let Some(from) = self.index_of(id) else { return };
        let target = target.min(self.blocks.len());
        let adjusted = if target > from { target - 1 } else { target };
        if adjusted == from {
            return;
        }
        let block = self.blocks.remove(from);
        self.blocks.insert(adjusted, block);
    }

    /// Move um bloco uma posicao para cima ou para baixo.
    ///
    /// E' o caminho acessivel (teclado) e o fallback para touch, onde o
    /// drag-and-drop HTML5 nao funciona.
    pub fn nudge(&mut self, id: BlockId, delta: isize) {
        let Some(from) = self.index_of(id) else { return };
        let to = from as isize + delta;
        if to < 0 || to as usize >= self.blocks.len() {
            return;
        }
        let block = self.blocks.remove(from);
        self.blocks.insert(to as usize, block);
    }
}
