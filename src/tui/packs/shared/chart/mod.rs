//! Per-cell colored chart engine (UX7.1) — replaces the ratatui `Chart`
//! line rendering for the braille/block glyph sets.
//!
//! # Model
//!
//! A history is a series of `(x, y)` samples drawn left-to-right into the
//! area. The plot fills **columns from the zero baseline** at vertical
//! resolution:
//!
//! - `Braille`: 4 sub-rows per text row (both braille dot columns light
//!   together, so each column is a dense 2-dot-wide stroke); a column at
//!   height `k/4` inside a text row renders `⣀ ⣰ ⣶ ⣿`.
//! - `Block` / `HalfBlock`: 8 sub-rows per text row through the block ramp
//!   `▁▂▃▄▅▆▇█` (block chars at 8 heights beat `Marker::Block`, which only
//!   knows full/blank cells).
//! - Height-1 plots (**sparklines**) always use the 8-level block ramp: one
//!   text row can only host 4 braille levels, which is exactly the cramped
//!   one-line braille this engine replaces.
//! - `Dot` / `Bar` are *not* drawn here — those charsets keep the classic
//!   ratatui `Chart` code path (see the per-widget fallbacks), so
//!   `marker_for` stays meaningful for them.
//!
//! # Sampling
//!
//! The series are treated as piecewise-linear in sample-index space. Each
//! column samples that interpolant at its center position (samples are
//! assumed evenly spaced in `x`, which the contract histories are), and when
//! several samples fall into one column the highest of them also counts —
//! peak preserving. The interpolation is what makes a 30-point history draw
//! a continuous band instead of dotted braille.
//!
//! # Color rule (deterministic)
//!
//! Every lit cell of a column takes one color:
//!
//! - When the column's top-most lit sub-row belongs to a series with a fixed
//!   role (multi-series views: cpu per-core lines, network RX/TX), the cell
//!   uses that series' role color. When several series reach the same
//!   height, the **first listed** series wins (the network widget passes RX
//!   before TX, so ties read as RX).
//! - Otherwise the cell is heat-colored from the top-most lit sub-row: the
//!   level `L` of the column (lit sub-rows over the area total `S`) maps to
//!   `gauge_gradient(L / S * 100, alert_at)` on the same role slots the
//!   gauges use (`good` below 50% of the axis, `warn` at 50–`alert_at`%,
//!   `alert` at/above `alert_at`% of the axis).

mod engine;
mod spark;

pub use engine::*;
pub use spark::*;

#[cfg(test)]
mod tests;
