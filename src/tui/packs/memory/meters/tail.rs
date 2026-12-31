//! Meter detail text and free-share braille spark.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{gauge_gradient, Painter};
use ratatui::prelude::*;

use crate::tui::packs::memory::options::FREE_SPARK_W;

use super::role::meter_role;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_tail(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    y: u16,
    x_end: u16,
    detail: &str,
    detail_w: u16,
    wide_enough: bool,
    spark_on: bool,
    free_spark: Option<&[f64]>,
    charset: ChartCharset,
    pct: f64,
    spark_alert: f64,
) {
    if wide_enough {
        let detail_x = x_end.saturating_sub(detail_w + if spark_on { 1 + FREE_SPARK_W } else { 0 });
        // The free amount is in the good role while there is headroom and
        // tightens through the same gauge ramp as the used share tightens
        // (gauge on the used pct = scarcity of the free amount).
        let free_color = to_color(palette[meter_role(pct, spark_alert)]);
        painter.text(detail_x, y, detail, Style::default().fg(free_color));
    }
    if spark_on {
        if let Some(series) = free_spark {
            let cells =
                chart::spark_cells(charset, series, FREE_SPARK_W as usize, 100.0, |free_pct| {
                    gauge_gradient((100.0 - free_pct).max(0.0), spark_alert)
                });
            let spark_x = x_end - FREE_SPARK_W;
            for (i, (glyph, cell_role)) in cells.iter().enumerate() {
                painter.put(
                    spark_x + i as u16,
                    y,
                    *glyph,
                    Style::default().fg(to_color(palette[*cell_role])),
                );
            }
        }
    }
}
