//! Sensors widget (UX8.4): per-core temperature grid with a heat ramp.
//!
//! The widget renders the per-core temperatures the snapshot exposes
//! (`CpuInfo.temp_c`, Linux); every value is colored by the temperature
//! ramp derived from the theme's good/warn/alert roles
//! ([`crate::tui::packs::shared::util::temp_color`]).
//! When the box width allows, the grid packs into columns (column-major,
//! like the cpu core grid) and rows that overflow the height are clipped.
//! The title carries the max temperature (same rule as the cpu widget:
//! `snapshot().cpu_temp`, falling back to the maximum per-core value).
//!
//! When **no** temperature data exists anywhere (`temp_c` is `None` on
//! every core — macOS, Windows, sensor-less hosts), the widget renders the
//! honest line `no temperature data` plus the load averages so the box is
//! never empty or dead. Load values are colored by their share of the
//! logical cores (same rule as the header). Leftover rows below the
//! temperatures (or the empty-state lines) host a load-average history
//! chart when the kernel tracks it and the area is wide enough.
//!
//! No widget-specific options are recognized (glyph keys only).
//!
//! The implementation is split by concern: [`render`] (entry point and
//! temperature grid) and [`rows`] (load line, history fill and the classic
//! `dot`/`bar` fallback). Only [`render`] is public.

mod render;
mod rows;

pub use render::render;

#[cfg(test)]
mod tests;
