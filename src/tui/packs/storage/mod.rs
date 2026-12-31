//! Storage widget: one single-line gradient row per mounted filesystem
//! (mount label, percent, bar; used/free amounts on wide rows with a
//! free-share braille bar when very wide — UX9.6) — UX7, with the
//! UX8.4 tall mode: when the box height allows at least three rows per
//! mount the rows become three-line meter blocks (mount line, `Used` bar
//! line, `Avail` bar line) so the per-disk bars scale with the box height.
//!
//! The `options` object (see `docs/widgets.md` "storage") selects mounts:
//!
//! ```json
//! { "disks": ["/", "/boot"] }
//! ```
//!
//! - `disks`: `"all"` (default) or an array of exact mount points; unknown
//!   entries are ignored and an empty selection falls back to every mount so
//!   the widget never goes blank.
//!
//! Rows never wrap and text never collides: below the full-detail width each
//! row shows `mount NN%` with the bar; below the compact width the text is
//! truncated with `…`. Only capacity metrics are rendered here — per-device
//! I/O speeds live in `disk_io`, because the model keys them by device name
//! and this widget never fabricates a device↔mount mapping. The `Avail`
//! meter uses `DiskInfo.available_space` (what the OS reports usable); the
//! used bar role follows the disk alert threshold, the avail bar mirrors it
//! inverted through the same ramp.
//!
//! The implementation is split by concern: [`render`] (entry point and
//! rows), [`rows`] (the tall meter blocks) and [`selection`] (`disks`). Only
//! [`render`] is public.

mod render;
mod rows;
mod selection;

pub use render::render;

#[cfg(test)]
mod tests;
