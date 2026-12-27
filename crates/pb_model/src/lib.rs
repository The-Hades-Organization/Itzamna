//! Document model of the page builder.
//!
//! This crate is deliberately free of UI dependencies. It describes *what* a
//! landing page contains; `pb_blocks` describes how that is rendered and
//! `pb_export` describes how it becomes Rust code.

mod document;
mod format;
mod ids;
mod locale;
mod starter;
mod text_path;
mod theme;

pub mod blocks;

#[cfg(test)]
mod tests;

pub use document::{BlockInstance, Document};
pub use format::{FORMAT, ReadError, is_newer_format};
pub use ids::BlockId;
pub use locale::Locale;
pub use theme::{FontChoice, Oklch, Theme};

pub use blocks::{BlockKind, BlockProps};
