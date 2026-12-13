//! CPU widget options and display constants.

use crate::tui::packs::shared::options::{boolean, string};
use serde_json::Value;

/// History area narrower than this shows the numeric summary instead.
pub(crate) const CHART_MIN_WIDTH: u16 = 12;
/// Minimum bar width a single-column layout needs (used by the two-column
/// decision, not a hard truncation).
pub(crate) const BAR_MIN_WIDTH: u16 = 4;
/// Percent cell width (right-aligned `100%`).
pub(crate) const PCT_WIDTH: u16 = 4;
/// Frequency cell width (right-aligned `0.80GHz`).
pub(crate) const FREQ_WIDTH: u16 = 7;
/// Temperature cell width (right-aligned `47°`, up to `100°`).
pub(crate) const TEMP_WIDTH: u16 = 4;
/// The CPU model string shown in the title is capped to this many chars.
pub(crate) const MODEL_MAX_CHARS: usize = 44;
/// Watts at/above which the package-power share saturates the display
/// scale (a documented display ceiling — no TDP exists in the model).
pub(crate) const POWER_MAX_W: f64 = 200.0;
/// The power share alerts at this % of the display ceiling.
pub(crate) const POWER_ALERT_AT: f64 = 90.0;

/// The `show_temp` display preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TempPref {
    /// Show the per-core temperature cell when the data carries one.
    Auto,
    /// Always hide the cell.
    Off,
    /// Show it when data exists (`true` never fabricates a temperature).
    On,
}

impl TempPref {
    pub(crate) fn from_options(options: Option<&Value>) -> Self {
        match options.and_then(|o| string(o, "show_temp")) {
            Some("off") | Some("false") => TempPref::Off,
            Some("on") | Some("true") => TempPref::On,
            Some("auto") => TempPref::Auto,
            _ => match options.and_then(|o| boolean(o, "show_temp")) {
                Some(false) => TempPref::Off,
                Some(true) => TempPref::On,
                None => TempPref::Auto,
            },
        }
    }
}
