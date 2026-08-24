use pb_model::Document;

/// Historico de undo/redo por instantaneos do documento inteiro.
///
/// Documentos de landing page tem dezenas de blocos, nao milhares, entao clonar
/// o documento a cada edicao e' barato o bastante para dispensar um sistema de
/// comandos reversiveis — e nao ha' como um comando esquecer de se desfazer.
#[derive(Debug, Default)]
pub struct History {
    past: Vec<Document>,
    future: Vec<Document>,
}

/// Quantos passos guardar. Cinquenta cobre uma sessao de edicao inteira sem
/// deixar a memoria crescer sem limite.
const CAP: usize = 50;

impl History {
    /// Registra o estado anterior a uma edicao.
    pub fn record(&mut self, before: Document) {
        self.past.push(before);
        if self.past.len() > CAP {
            self.past.remove(0);
        }
        // Uma nova edicao invalida o caminho de redo.
        self.future.clear();
    }

    pub fn undo(&mut self, current: Document) -> Option<Document> {
        let previous = self.past.pop()?;
        self.future.push(current);
        Some(previous)
    }

    pub fn redo(&mut self, current: Document) -> Option<Document> {
        let next = self.future.pop()?;
        self.past.push(current);
        Some(next)
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Zera o historico. Usado ao trocar de pagina: desfazer nao pode
    /// atravessar documentos.
    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
    }
}
