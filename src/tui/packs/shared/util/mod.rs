//! Shared rendering helpers for the xtop widget crates.
//!
//! Formatting and palette-index helpers that are not part of the
//! `xtop-widget-api` contract, plus the shared render prologues: widget
//! frames, per-layout-node glyph resolution ([`resolved_charset`] /
//! [`resolved_borders`]) and the small direct-buffer painter ([`Painter`])
//! the widget crates and the chart engine ([`crate::tui::packs::shared::chart`]) draw through.
//! Glyph mapping (colors, borders, chart markers) deliberately lives in the
//! contract crate: `crate::core::render::glyph`.
//!
//! # Palette roles (DR-UX3)
//!
//! Every color a widget paints comes from the theme palette
//! (`state.theme_palette()`, 16 RGB entries) through `glyph::to_color`; the
//! palette *indices* are the semantic roles below. The names mirror the role
//! table documented in the kernel's `docs/customization.md` (corrected to
//! actual usage) and in `docs/widgets.md`. Renderers must never use a raw
//! index where one of these names applies, and never invent an undocumented
//! slot.
//!
//! | Const | Index | Role (actual widget usage) |
//! |---|---|---|
//! | [`ROLE_BG`] | 0 | background |
//! | [`ROLE_ALERT`] | 1 | alert/high fill (cpu/mem gauges past their threshold, avg cpu chart line, hot chart cells) |
//! | [`ROLE_GOOD`] | 2 | good/normal fill (low gradient stop, RAM chart line, battery fill) |
//! | [`ROLE_WARN`] | 3 | warning fill (gradient mid stop) |
//! | [`ROLE_RX`] | 4 | read/download metric (network RX values, disk_io read gauges) |
//! | [`ROLE_TX`] | 5 | write/upload metric (network TX values, disk_io write gauges; gpu fill) |
//! | [`ROLE_ACCENT`] | 6 | accent (processes header/selection, help keys) |
//! | [`ROLE_FG`] | 7 | foreground text |
//! | [`ROLE_DIM`] | 8 | dim/separator (zebra rows, column separators, chart dividers) |
//! | [`ROLE_SERIES_START`]..[`ROLE_SERIES_END`] | 9..15 | multi-series ramp (per-core chart lines) |
//!
//! # Glyph option resolution (UX7.4)
//!
//! Layout nodes may set `charset` and `borders` keys on their widget
//! `options` object (serde spellings of the contract enums). The helpers in
//! this module resolve the effective value once for every widget:
//! **layout-node option > the style-config value (`state.charset(name)` /
//! `state.borders(name)`) > the contract default**. When the node sets
//! nothing, the config value wins exactly as before.

mod format;
mod frame;
mod painter;
mod roles;

pub use format::*;
pub use frame::*;
pub use painter::*;
pub use roles::*;

#[cfg(test)]
mod tests;
