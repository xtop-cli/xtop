//! Storage row-width and spark thresholds.

/// At/above this inner width rows append the `used/total` detail text.
pub(super) const FULL_WIDTH: u16 = 36;
/// Below this inner width rows become `mount NN%` text only.
pub(super) const TEXT_ONLY_MAX: u16 = 11;
/// Percent cell width (right-aligned `100%`).
pub(crate) const PCT_WIDTH: u16 = 4;
/// Tall mode needs at least this width (labels + bars of the meter blocks).
pub(super) const TALL_MIN_WIDTH: u16 = 18;
/// Width of the per-row free-share braille spark (UX9.6).
pub(super) const FREE_SPARK_W: u16 = 6;
/// The free-share spark needs at least this inner width to appear (rows
/// stay dense; narrower rows keep the bar/detail tiers).
pub(super) const SPARK_MIN_WIDTH: u16 = 60;
