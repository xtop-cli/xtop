//! Semantic palette roles, gauge gradients and the temperature ramp.

use crate::core::render::glyph::to_color;
use ratatui::style::Color;

// Semantic palette-role indices (see the table in the module docs).
pub const ROLE_BG: usize = 0;
pub const ROLE_ALERT: usize = 1;
pub const ROLE_GOOD: usize = 2;
pub const ROLE_WARN: usize = 3;
pub const ROLE_RX: usize = 4;
pub const ROLE_TX: usize = 5;
pub const ROLE_ACCENT: usize = 6;
pub const ROLE_FG: usize = 7;
pub const ROLE_DIM: usize = 8;
/// First slot of the bright series ramp (9..15 = 7 series colors).
pub const ROLE_SERIES_START: usize = 9;
/// One past the last slot of the bright series ramp.
pub const ROLE_SERIES_END: usize = 16;

/// Returns a palette role for gauge color based on percentage:
/// `alert`-red when at/over the threshold, warn-yellow at >= 50%, good-green
/// otherwise.
pub fn gauge_gradient(pct: f64, alert_at: f64) -> usize {
    if pct >= alert_at {
        ROLE_ALERT
    } else if pct >= 50.0 {
        ROLE_WARN
    } else {
        ROLE_GOOD
    }
}

/// Cycle a multi-series index through the bright ramp (9..15): series 0 → 9,
/// series 1 → 10, ..., series 7 → 9 again.
pub fn series_role(series_idx: usize) -> usize {
    ROLE_SERIES_START + (series_idx % (ROLE_SERIES_END - ROLE_SERIES_START))
}

// ---------------------------------------------------------------------------
// Temperature colors (UX8.4)
// ---------------------------------------------------------------------------
//
// Temperature UI (cpu per-core cells, the sensors widget) is colored by a
// ramp derived from the theme's own gauge roles — `good` (2) at/under the
// cool anchor, `alert` (1) at/over the hot anchor, with the intermediate
// colors *interpolated between the role colors* so every temperature degree
// between the anchors gets its own hue. No new palette slot is invented:
// the ramp endpoints are exactly the documented role colors, so the role
// table stays consistent and low-contrast role colors lifted by the kernel
// at theme load propagate into the ramp.

/// At/under this temperature (°C) the ramp is the `good` role color.
pub const TEMP_COOL_C: f32 = 45.0;
/// At this temperature the ramp passes the `warn` role color.
pub const TEMP_WARM_C: f32 = 60.0;
/// At/over this temperature the ramp is the `alert` role color.
pub const TEMP_HOT_C: f32 = 80.0;

fn lerp_channel(a: u8, b: u8, t: f64) -> u8 {
    (a as f64 + (b as f64 - a as f64) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

/// Channel-wise linear interpolation between two palette entries.
fn lerp_color(a: [u8; 3], b: [u8; 3], t: f64) -> [u8; 3] {
    [
        lerp_channel(a[0], b[0], t),
        lerp_channel(a[1], b[1], t),
        lerp_channel(a[2], b[2], t),
    ]
}

/// The ramp color for a temperature in °C over the theme palette:
/// `good → warn` between [`TEMP_COOL_C`] and [`TEMP_WARM_C`], then
/// `warn → alert` up to [`TEMP_HOT_C`]; values outside the anchors clamp to
/// the endpoint role color.
pub fn temp_color(palette: &[[u8; 3]; 16], temp_c: f32) -> Color {
    let cool = palette[ROLE_GOOD];
    let warm = palette[ROLE_WARN];
    let hot = palette[ROLE_ALERT];
    let t = temp_c.clamp(TEMP_COOL_C, TEMP_HOT_C);
    let rgb = if t <= TEMP_WARM_C {
        let span = (TEMP_WARM_C - TEMP_COOL_C).max(1.0);
        lerp_color(cool, warm, ((t - TEMP_COOL_C) / span) as f64)
    } else {
        let span = (TEMP_HOT_C - TEMP_WARM_C).max(1.0);
        lerp_color(warm, hot, ((t - TEMP_WARM_C) / span) as f64)
    };
    to_color(rgb)
}
