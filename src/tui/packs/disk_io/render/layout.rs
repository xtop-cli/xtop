//! Disk I/O row-width and chart thresholds.

/// At/above this inner width rows show the rate bars.
pub(crate) const BAR_WIDTH_MIN: u16 = 30;
/// Rate text uses space-less units below this width (`0B/s` vs `0 B/s`).
pub(crate) const COMPACT_MAX: u16 = 18;
/// The history chart needs at least this inner width.
pub(super) const CHART_MIN_WIDTH: u16 = 16;
