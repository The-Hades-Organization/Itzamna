//! The page builder's catalog of renderable blocks.
//!
//! This crate is shared by the editor and the exported project: the same component
//! tree draws the canvas and the published page. No markup is generated as a string
//! anywhere.

pub mod blocks;
pub mod editable;
pub mod hint;
pub mod icon;
pub mod ui;
mod url;

pub use blocks::{Page, RenderBlock};
