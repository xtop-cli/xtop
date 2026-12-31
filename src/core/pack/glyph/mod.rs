//! Glyph styles shared by every widget pack, with the canonical mappings to
//! ratatui's drawing primitives.
//!
//! Packs MUST NOT re-implement these mappings — they import [`to_color`],
//! [`border_for`] and [`marker_for`] here, so the same configuration draws
//! identically in every pack (single source of truth, DR-2). The kernel only
//! stores the contract enums ([`ChartCharset`], [`WidgetBorders`]); turning
//! them into glyphs is this module's job.

mod borders;
mod charset;
mod color;

#[cfg(test)]
mod tests;

pub use borders::{border_for, WidgetBorders, ASCII_BORDER};
pub use charset::{marker_for, ChartCharset};
pub use color::to_color;
