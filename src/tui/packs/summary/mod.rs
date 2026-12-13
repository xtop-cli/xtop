//! Summary widget (UX8.4): a compact always-filled panel of aggregate
//! numbers — load average 1/5/15, CPU/memory gauges, process counts,
//! uptime — with a small load-average history when the kernel tracks it.
//!
//! Content stack (top to bottom, each line single-row and truncated with
//! `…`, never wrapped):
//!
//! 1. `Load 2.81 2.30 2.42` — values colored through the gauge ramp by
//!    their share of the logical cores (`logical_core_count()`), same rule
//!    as the header. When the box leaves no room for the load history chart
//!    below and the width allows it, a mini block-ramp sparkline of the
//!    `load_history()` window (auto-scaled to its own visible peak) trails
//!    the line.
//! 2. `CPU` gauge row — machine average usage, percent cell + role-colored
//!    bar; a dim core count trails wide rows.
//! 3. `Mem` gauge row — used percent + bar; the `used/total` detail trails
//!    wide rows.
//! 4. `Procs 264 Run 2 Zomb 1 …` — total processes plus per-state counts
//!    derived from `ProcessInfo.state` when the strings are usable (run /
//!    sleep / zombie / idle / stop buckets by substring match, everything
//!    else folds into the rest); empty/unknown states show the plain
//!    total. Nothing is fabricated: counts come from the snapshot's process
//!    list only.
//! 5. `Uptime 0d 7h 27m 9s`.
//!
//! When the box is taller than the five content rows the leftover rows host
//! the load-average history chart through the chart engine
//! ([`crate::tui::packs::shared::chart`]; auto-scaled to the visible window peak — a
//! trend view — and painted in the good role, same scale/color as the
//! inline sparkline). No widget-specific options are recognized (glyph keys
//! only).
//!
//! The implementation is split by concern: [`render`] (entry point), [`rows`]
//! (the content rows) and [`charts`] (load plot, sparkline and the classic
//! `dot`/`bar` fallback). Only [`render`] is public.

mod charts;
mod render;
mod rows;

pub use render::render;

#[cfg(test)]
mod tests;
