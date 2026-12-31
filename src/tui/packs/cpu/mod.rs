//! CPU widget: normalized per-core rows (label, percent, optional
//! frequency, gradient bar) and the history chart (UX7).
//!
//! Rendering is the redesigned default in every mode; the `options` object
//! (see `docs/widgets.md` "cpu") refines it:
//!
//! ```json
//! { "chart": "per-core", "cores": "0,2,4-7", "show_freq": true }
//! ```
//!
//! - `chart`: `"average"` (default) draws the machine-wide average history;
//!   `"per-core"` draws one series per shown core, colored from the bright
//!   series ramp (slots 9..15).
//! - `cores`: `"all"` (default) or a subset spec `"0,2,4-7"` restricting the
//!   core rows and the per-core chart.
//! - `show_freq`: `false` (default); when `true` the per-core rows append the
//!   core frequency (dim, right-aligned) whenever any core reports one.
//! - `show_temp`: `"auto"` (default) — the per-core temperature cell
//!   (`47°`, colored by the temperature ramp from the theme's good/warn/
//!   alert roles, see [`crate::tui::packs::shared::util::temp_color`]) appears whenever the
//!   snapshot carries a per-core temperature (`CpuInfo.temp_c`, Linux);
//!   `false` hides it, `true` forces it on. Temperatures are never
//!   fabricated: with no `Some` temperature anywhere the cell stays hidden
//!   even under `true`.
//!
//! Every widget also honors the glyph keys `charset`/`borders` (see
//! `docs/widgets.md` "Glyph options"); the history area uses the resolved
//! charset through the chart engine ([`crate::tui::packs::shared::chart`]).
//!
//! The implementation is split by concern: [`options`] (view constants and
//! `show_temp`), [`render`] (entry point and composition), [`rows`] (the
//! per-core grid) and [`chart`] (unified row, history plot and the classic
//! `dot`/`bar` fallback). Only [`render`] is public.

mod chart;
mod options;
mod render;
mod rows;

pub use render::render;

#[cfg(test)]
mod tests;
