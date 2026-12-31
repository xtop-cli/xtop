//! Trailing mini block-ramp load sparkline.

use crate::core::pack::glyph::ChartCharset;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{Painter, ROLE_GOOD};
use ratatui::prelude::*;

/// Trailing mini block-ramp sparkline of the load history on the load row
/// (auto-scaled to the visible window peak; fixed `good` color).
pub(crate) fn sparkline(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    inner: Rect,
    y: u16,
    load_hist: &[(f64, f64)],
    width: u16,
) {
    let peak = load_hist.iter().map(|&(_, v)| v).fold(0.0_f64, f64::max);
    if peak <= 0.0 || width < 2 {
        return;
    }
    let area = Rect::new(inner.x + inner.width - width, y, width, 1);
    let spec = chart::Spec {
        series: &[chart::Series {
            values: load_hist,
            role: Some(ROLE_GOOD),
        }],
        y_max: peak * 1.2 + 0.01,
        alert_at: 100.0,
    };
    chart::draw(painter, palette, area, ChartCharset::Braille, &spec);
}
