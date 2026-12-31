//! Network row-width and chart thresholds.

/// Below this inner width the widget shows the aggregate lines only.
pub(crate) const ROWS_MIN_WIDTH: u16 = 26;
/// At/above this width rows add the activity bar.
pub(crate) const BAR_MIN_WIDTH: u16 = 41;
/// At/above this width rows add the cumulative totals.
pub(crate) const TOT_MIN_WIDTH: u16 = 60;
/// The history chart needs at least this inner width.
pub(crate) const CHART_MIN_WIDTH: u16 = 16;
/// Width of the per-row activity bar.
pub(crate) const BAR_WIDTH: u16 = 4;
/// Cap for the interface name column.
pub(crate) const NAME_WIDTH: usize = 8;
