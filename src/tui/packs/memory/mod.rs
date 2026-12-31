//! Memory widget: clean RAM/Available/SWAP section rows (label, percent,
//! gradient bar; used/free amounts and the RAM free-share braille spark on
//! wide rows — UX9.6) plus the RAM history chart (UX7 + UX8.4).
//!
//! This is the redesigned default rendering; the `options` object (see
//! `docs/widgets.md` "memory") only refines which sections show:
//!
//! ```json
//! { "sections": ["memory", "available", "swap"] }
//! ```
//!
//! - `sections`: an array choosing `"memory"`, `"available"` and/or
//!   `"swap"`; absent or unparseable keeps all three. RAM uses the
//!   alert/gradient roles; the available row mirrors the used percentage
//!   inverted (the bar fills with the *available* share, colored through the
//!   same gauge ramp on `100 - available%`, so it turns alert-red when the
//!   machine runs out of headroom) and only renders when the snapshot can
//!   derive it (`MemoryInfo.available` with a nonzero total); swap turns
//!   alert-red once its percentage crosses the memory alert threshold.
//!
//! The history chart below the rows uses the resolved chart charset
//! (`charset` option or config; braille by default) through the chart
//! engine ([`crate::tui::packs::shared::chart`]). Below the chart's minimum width the
//! rows themselves are the summary — text never collides with bars or
//! borders. The extended cache/PSI/zram line renders only when at least one
//! of those fields carries a real measurement.
//!
//! The implementation is split by concern: [`options`] (section selection),
//! [`render`] (entry point and composition), [`meters`] (the meter rows) and
//! [`chart`] (the classic `dot`/`bar` fallback). Only [`render`] is public.

mod chart;
mod meters;
mod options;
mod render;

pub use render::render;

#[cfg(test)]
mod tests;
