use serde::{Deserialize, Serialize};

/// Identificador de um bloco dentro de um documento.
///
/// E' um contador local ao documento, nao um UUID: os ids so' precisam ser
/// unicos dentro da pagina, e isso evita depender de `getrandom` no wasm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockId(pub u64);

impl std::fmt::Display for BlockId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "b{}", self.0)
    }
}
