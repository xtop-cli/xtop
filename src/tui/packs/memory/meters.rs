//! The RAM/AVL/SWP meter rows.

use crate::core::render::glyph::{to_color, ChartCharset};
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{
    block_bar, format_used_free, format_used_over_total, gauge_gradient, Painter, ROLE_ALERT,
    ROLE_FG,
};
use ratatui::prelude::*;

use crate::tui::packs::memory::options::{
    FREE_SPARK_W, LABEL_PREFIX, PCT_WIDTH, USED_FREE_MIN_WIDTH,
};

/// The gauge role for a memory meter: alert past the threshold, gradient
/// below.
pub(crate) fn meter_role(pct: f64, alert_at: f64) -> usize {
    if pct > alert_at {
        ROLE_ALERT
    } else {
        gauge_gradient(pct, alert_at)
    }
}

/// One meter row: `label`, a right-aligned percent cell, then the gradient
/// bar. The right-side detail depends on the caller:
///
/// - `free: Some(f)` — the row shows the **used and free amounts**
///   (`used 8.0 GB · free 7.0 GB`, UX9.6): the free amount is drawn in the
///   good role (the gauge ramp of the used share, so a machine running out
///   of headroom reads warn/alert), `free: None` keeps the classic
///   `used/total` text.
/// - `free_spark: Some(series)` — a `FREE_SPARK_W` braille spark of the
///   **free share over time** trails the detail (only the RAM row has a
///   history to derive it from: `100 − used%` per sample of the kernel's
///   used-percent history); each cell is colored by the scarcity of the
///   free share (gauge ramp on the implied used share), so a cramped
///   machine paints low red glyphs.
///
/// The bar keeps at least 6 cells whenever the detail is drawn; rows are
/// always single logical lines, never wrapped. Returns the y below the row.
#[allow(clippy::too_many_arguments)]
pub(crate) fn meter_row(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    label: &str,
    used: u64,
    total: u64,
    pct: f64,
    role: usize,
    palette: &[[u8; 3]; 16],
    charset: ChartCharset,
    free: Option<u64>,
    free_spark: Option<&[f64]>,
    spark_alert: f64,
) -> u16 {
    let color = to_color(palette[role]);

    painter.text(
        inner.x,
        y,
        label,
        Style::default()
            .fg(to_color(palette[ROLE_FG]))
            .add_modifier(Modifier::BOLD),
    );

    let pct_text = format!("{:.0}%", pct);
    let x_pct = inner.x + LABEL_PREFIX + PCT_WIDTH.saturating_sub(pct_text.len() as u16);
    painter.text(
        x_pct,
        y,
        &pct_text,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    );

    let x_bar = inner.x + LABEL_PREFIX + PCT_WIDTH + 1;
    let x_end = inner.x + inner.width;
    let bar_total = x_end.saturating_sub(x_bar);
    let detail = match free {
        Some(f) => format_used_free(used, f),
        None => format_used_over_total(used, total),
    };
    let detail_w = detail.len() as u16;
    // The used/free detail needs a little more room than used/total; the
    // free braille spark only when the bar still keeps 6 cells after both.
    let wide_enough = inner.width >= USED_FREE_MIN_WIDTH && bar_total >= 6 + 1 + detail_w;
    let detail_w = if wide_enough { detail_w } else { 0 };
    let spark_on = wide_enough
        && free.is_some()
        && free_spark.is_some_and(|s| s.len() >= 2)
        && bar_total >= 6 + 1 + detail_w + 1 + FREE_SPARK_W;
    // Tail layout, right to left: the free-share spark (rightmost, when
    // it fits), then the detail text; the bar keeps at least 6 cells.
    let tail_w = if spark_on {
        1 + FREE_SPARK_W + detail_w
    } else if wide_enough {
        detail_w
    } else {
        0
    };
    let bar_w = bar_total.saturating_sub(tail_w + if wide_enough { 1 } else { 0 });
    if bar_w > 0 {
        block_bar(painter, x_bar, y, bar_w, pct, Style::default().fg(color));
    }
    if wide_enough {
        let detail_x = x_end.saturating_sub(detail_w + if spark_on { 1 + FREE_SPARK_W } else { 0 });
        // The free amount is in the good role while there is headroom and
        // tightens through the same gauge ramp as the used share tightens
        // (gauge on the used pct = scarcity of the free amount).
        let free_color = to_color(palette[meter_role(pct, spark_alert)]);
        painter.text(detail_x, y, &detail, Style::default().fg(free_color));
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
    y + 1
}
