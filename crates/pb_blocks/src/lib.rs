//! Catalogo de blocos renderizaveis do page builder.
//!
//! Este crate e' compartilhado entre o editor e o projeto exportado: e' a
//! mesma arvore de componentes que desenha o canvas e a pagina publicada.
//! Nenhum markup e' gerado como string em lugar nenhum.

pub mod blocks;
pub mod editable;
pub mod icon;
pub mod ui;

pub use blocks::{Page, RenderBlock};
