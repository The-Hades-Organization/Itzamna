//! Modelo de documento do page builder.
//!
//! Este crate e' deliberadamente livre de dependencias de UI. Ele descreve
//! *o que* uma landing page contem; `pb_blocks` descreve como isso e' renderizado
//! e `pb_export` descreve como isso vira codigo Rust.

mod document;
mod ids;
mod text_path;
mod theme;

pub mod blocks;

#[cfg(test)]
mod tests;

pub use document::{BlockInstance, Document};
pub use ids::BlockId;
pub use theme::{FontChoice, Oklch, Theme};

pub use blocks::{BlockKind, BlockProps};
