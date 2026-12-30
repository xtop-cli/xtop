//! Summary layout thresholds.

/// The load chart below the content rows needs at least this inner width.
pub(crate) const CHART_MIN_WIDTH: u16 = 12;
/// Percent cell width (right-aligned `100%`).
pub(crate) const PCT_WIDTH: u16 = 4;
/// The inline sparkline needs this many spare columns on the load row.
pub(super) const SPARK_MIN_SPARE: u16 = 8;
/// Content rows: Load, CPU, Mem, Procs, Uptime.
pub(super) const CONTENT_ROWS: u16 = 5;
