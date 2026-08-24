use leptos::prelude::*;
use pb_model::{BlockId, BlockKind, Document};

use super::history::History;

/// Largura de previa do canvas.
///
/// Como os blocos usam container queries, encolher o canvas ja' reposiciona o
/// conteudo — nao e' preciso iframe nem simulacao de viewport.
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

    pub fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop",
            Self::Tablet => "Tablet",
            Self::Mobile => "Celular",
        }
    }

    pub const ALL: [Self; 3] = [Self::Desktop, Self::Tablet, Self::Mobile];
}

/// Qual painel lateral esta' aberto.
///
/// So' tem efeito em telas estreitas, onde a paleta e o inspetor viram gavetas
/// sobrepostas. A partir de `lg` as duas colunas ficam sempre visiveis e o
/// sinal e' ignorado pelo CSS — o que deixa qualquer codigo escrever nele sem
/// precisar antes descobrir o tamanho da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Palette,
    Inspector,
}

/// Situacao do salvamento automatico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveState {
    Saved,
    Pending,
    Saving,
    Failed(String),
}

impl SaveState {
    pub fn label(&self) -> String {
        match self {
            Self::Saved => "Salvo".into(),
            Self::Pending => "Alterações não salvas".into(),
            Self::Saving => "Salvando…".into(),
            Self::Failed(e) => format!("Falha ao salvar: {e}"),
        }
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Self::Failed(_))
    }
}

/// Todo o estado do editor, compartilhado por contexto.
#[derive(Clone, Copy)]
pub struct EditorState {
    /// Id da linha no banco correspondente ao documento aberto.
    pub doc_id: RwSignal<String>,
    pub save_state: RwSignal<SaveState>,
    pub doc: RwSignal<Document>,
    pub selected: RwSignal<Option<BlockId>>,
    pub viewport: RwSignal<Viewport>,
    /// Gaveta aberta em tela estreita. Ver [`Panel`].
    pub panel: RwSignal<Option<Panel>>,
    /// Posicao de insercao sob o cursor durante um arraste, ou `None` fora dele.
    pub drop_index: RwSignal<Option<usize>>,
    /// O que esta' sendo arrastado, ou `None` fora de um arraste.
    ///
    /// O payload vive aqui e nao no `dataTransfer` porque durante `dragover` o
    /// navegador opera em modo protegido e `getData` devolve string vazia — so'
    /// a lista de *tipos* e' legivel. Como o arraste nunca sai desta pagina, um
    /// signal e' mais simples e mais confiavel.
    pub drag: RwSignal<Option<DragPayload>>,
    history: RwSignal<History>,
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
        }
    }

    /// Abre a gaveta, ou fecha se ja' era a aberta.
    pub fn toggle_panel(&self, panel: Panel) {
        self.panel.update(|open| {
            *open = if *open == Some(panel) { None } else { Some(panel) };
        });
    }

    pub fn close_panel(&self) {
        self.panel.set(None);
    }

    /// Aplica uma mudanca ao documento, registrando o estado anterior.
    ///
    /// Todo caminho de edicao passa por aqui; nao existe escrita direta em
    /// `doc`, senao o historico ficaria com buracos.
    pub fn edit(&self, f: impl FnOnce(&mut Document)) {
        let before = self.doc.get_untracked();
        self.history.update(|h| h.record(before));
        self.doc.update(f);
    }

    pub fn undo(&self) {
        let current = self.doc.get_untracked();
        let restored = self.history.try_update(|h| h.undo(current)).flatten();
        if let Some(doc) = restored {
            self.doc.set(doc);
            self.prune_selection();
        }
    }

    pub fn redo(&self) {
        let current = self.doc.get_untracked();
        let restored = self.history.try_update(|h| h.redo(current)).flatten();
        if let Some(doc) = restored {
            self.doc.set(doc);
            self.prune_selection();
        }
    }

    pub fn can_undo(&self) -> bool {
        self.history.with(|h| h.can_undo())
    }

    pub fn can_redo(&self) -> bool {
        self.history.with(|h| h.can_redo())
    }

    /// Limpa a selecao se o bloco selecionado deixou de existir — o que acontece
    /// ao desfazer a insercao de um bloco.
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

    /// Troca o documento aberto.
    ///
    /// Limpa o historico junto: desfazer que atravessasse paginas restauraria
    /// blocos de um documento dentro de outro.
    pub fn open(&self, id: String, doc: Document) {
        self.history.update(|h| h.clear());
        self.selected.set(None);
        self.drop_index.set(None);
        self.drag.set(None);
        self.doc.set(doc);
        self.doc_id.set(id);
        self.save_state.set(SaveState::Saved);
    }
}

/// O que um arraste esta' carregando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragPayload {
    /// Um bloco novo, vindo da paleta.
    New(BlockKind),
    /// Um bloco existente sendo reordenado.
    Move(BlockId),
}

/// Recupera o estado do editor do contexto.
///
/// Entra em panico se chamado fora da arvore do editor, o que so' pode ser um
/// erro de programacao.
pub fn use_editor() -> EditorState {
    use_context::<EditorState>().expect("EditorState nao fornecido pela arvore do editor")
}
