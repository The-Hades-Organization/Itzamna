use serde::{Deserialize, Serialize};

/// Identifier of a block within a document.
///
/// It is a counter local to the document, not a UUID: ids only need to be unique
/// within the page, and this avoids depending on `getrandom` in wasm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlockId(pub u64);

impl std::fmt::Display for BlockId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "b{}", self.0)
    }
}
