//! The unified usage + temperature + power row (UX9.5).

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{gauge_gradient, temp_color, Painter, ROLE_DIM, TEMP_HOT_C};
use ratatui::prelude::*;

use crate::tui::packs::cpu::options::{POWER_ALERT_AT, POWER_MAX_W};

use super::classic::classic_usage_row;
use super::segments::draw_segments;

/// The unified usage + temperature + power row (UX9.5): word tokens with
/// their real values interleaved with colored bar portions, all on one
/// line — the row is its own legend (usage / temp / power). Segments only
/// appear for data that is `Some`: the temp segment needs at least one
/// per-core temperature, the power segment the package RAPL readout. When
/// only the usage exists the row is the classic average bar.
///
/// Every portion is an honest share: the usage fill is `avg`% of its chunk,
/// the temp fill `t / 80°C`, the power fill `w / POWER_MAX_W`; the colors
/// are the gauge gradient (usage), the temperature ramp (temp) and the
/// power gauge ramp. Nothing is drawn when the widget only has usage —
/// that is the classic average bar — and the row never paints empty
/// garbage beyond the last portion.
#[allow(clippy::too_many_arguments)]
pub(crate) fn unified_bar_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    avg: f64,
    max_temp: Option<f32>,
    power: Option<f64>,
) {
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);
    let width = inner.width;

    let usage_color = to_color(palette[gauge_gradient(avg, state.alerts().cpu_high)]);
    let temp = max_temp.map(|t| {
        let pct = (t / TEMP_HOT_C * 100.0).clamp(0.0, 100.0) as f64;
        (t, temp_color(palette, t), pct)
    });
    let power = power.map(|w| {
        let pct = (w / POWER_MAX_W * 100.0).clamp(0.0, 100.0);
        (
            w,
            to_color(palette[gauge_gradient(pct, POWER_ALERT_AT)]),
            pct,
        )
    });

    // Classic average bar when the temp/power data does not exist: the row
    // never turns into a fabricated multi-segment gauge.
    if temp.is_none() && power.is_none() {
        classic_usage_row(painter, inner, y, avg, usage_color);
        return;
    }

    // Segment chunks adapt to the row width; below the minimum the row is
    // plain text (truncated by the painter at the frame edge).
    let chunk = if width >= 66 {
        8
    } else if width >= 50 {
        6
    } else if width >= 38 {
        4
    } else {
        0
    };
    let end = inner.x + inner.width;
    draw_segments(
        painter,
        dim,
        inner,
        y,
        end,
        avg,
        usage_color,
        temp,
        power,
        chunk,
    );
}
