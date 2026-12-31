//! Chart series and plot specification types.

/// One history line: `values` in ascending `x`, `role = Some(slot)` for a
/// fixed series color (used as-is), `None` for the heat ramp.
#[derive(Debug, Clone, Copy)]
pub struct Series<'a> {
    pub values: &'a [(f64, f64)],
    pub role: Option<usize>,
}

/// What to plot.
#[derive(Debug, Clone, Copy)]
pub struct Spec<'a> {
    pub series: &'a [Series<'a>],
    /// Y-axis ceiling; values at/above it clip at the top row.
    pub y_max: f64,
    /// Heat threshold in % of the axis (feeds `gauge_gradient`).
    pub alert_at: f64,
}
