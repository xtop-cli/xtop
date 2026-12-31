//! Sensors grid and chart thresholds.

/// The load chart needs at least this inner width.
pub(crate) const CHART_MIN_WIDTH: u16 = 12;
/// Bar fill endpoint: a core at/over this temperature shows a full bar.
pub(super) const BAR_HOT_C: f32 = 80.0;
/// Temperature cell width (right-aligned `100°`).
pub(super) const TEMP_CELL: u16 = 4;
