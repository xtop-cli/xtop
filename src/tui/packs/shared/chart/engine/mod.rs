//! The per-cell chart engine and the classic ratatui fallback helper.

mod legacy;
mod levels;
mod paint;
mod render;
mod sample;
mod spec;

pub use legacy::{engine_charset, legacy_chart};
pub use render::draw;
pub use spec::{Series, Spec};

pub(super) use levels::{BLOCK_LEVELS, BLOCK_PER_ROW, BRAILLE_LEVELS, BRAILLE_PER_ROW};
