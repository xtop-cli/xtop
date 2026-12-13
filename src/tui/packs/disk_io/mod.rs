//! Disk I/O widget: one single-line read/write row per device (UX7) plus a
//! machine-wide read/write history chart in the leftover rows (UX8.4).
//!
//! Colors follow the direction roles: reads use [`crate::tui::packs::shared::util::ROLE_RX`]
//! (palette slot 4) and writes [`crate::tui::packs::shared::util::ROLE_TX`] (slot 5), the same
//! roles the network widget uses for its RX/TX streams (DR-UX3).
//!
//! Rows never wrap: wide rows show name, read and write rates, and small
//! rate bars scaled to the fastest device in the view; below the compact
//! width rows fall back to `name R rate W rate` (space-less units on very
//! narrow boxes) and are finally truncated with `…` — text never collides
//! with the frame.
//!
//! When the widget is wide enough and the contract tracks the aggregate
//! disk histories (`disk_read_history()`/`disk_write_history()`, additive
//! UX8.3 surface; both empty → text rows only), the leftover rows below the
//! devices host the dual read/write braille chart: reads role 4, writes
//! role 5, the y-axis the visible peak of both series — mirror of the
//! network chart geometry. The rows are per-device and the histories are
//! machine-wide aggregates, exactly like the network rows vs its aggregate
//! history; no per-device history exists in the contract.
//!
//! The implementation is split by concern: [`render`] (entry point and chart
//! composition), [`rows`] (per-device rows) and [`chart`] (the classic
//! `dot`/`bar` fallback). Only [`render`] is public.

mod chart;
mod render;
mod rows;

pub use render::render;

#[cfg(test)]
mod tests;
