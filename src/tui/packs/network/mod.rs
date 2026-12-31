//! Network widget: single-line per-interface rate rows plus the machine-wide
//! RX/TX history chart (UX7).
//!
//! Default and options-driven layouts share this design; the `options`
//! object (see `docs/widgets.md` "network") selects which interfaces the
//! rows and the aggregate lines cover:
//!
//! ```json
//! { "ifaces": ["eth0", "wlan0"] }
//! ```
//!
//! - `ifaces`: `"all"` (default) or an array of interface names.
//!
//! Rows are single logical lines — they never wrap. Width tiers:
//!
//! - `>= 60` — per-interface: name, activity bar, RX and TX rates
//!   (direction roles) and the dim cumulative totals.
//! - `>= 41` — per-interface: name, activity bar, RX and TX rates.
//! - `>= 26` — per-interface: name, RX and TX rates.
//! - `< 26` — two aggregate lines (RX/TX rates + totals over the selection),
//!   truncated with `…` when the row does not fit.
//!
//! The RX/TX history chart (dual series, [`crate::tui::packs::shared::chart`] per-cell
//! coloring: RX role 4 / TX role 5, highest-top series wins per cell, ties
//! read as RX) is drawn below the rows when the box is at least
//! `CHART_MIN_WIDTH` wide and the rows leave at least one text row; the
//! chart uses the resolved chart charset (config or the `charset` option).
//!
//! The implementation is split by concern: [`render`] (entry point and chart
//! composition), [`rows`] (per-interface rows), [`aggregate`] (selection
//! totals), [`selection`] (`ifaces`) and [`chart`] (the classic `dot`/`bar`
//! fallback). Only [`render`] is public.

mod aggregate;
mod chart;
mod render;
mod rows;
mod selection;

pub use render::render;

#[cfg(test)]
mod tests;
