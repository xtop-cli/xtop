//! Meter role selection.

use crate::tui::packs::shared::util::{gauge_gradient, ROLE_ALERT};

/// The gauge role for a memory meter: alert past the threshold, gradient
/// below.
pub(crate) fn meter_role(pct: f64, alert_at: f64) -> usize {
    if pct > alert_at {
        ROLE_ALERT
    } else {
        gauge_gradient(pct, alert_at)
    }
}
