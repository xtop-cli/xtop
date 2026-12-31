//! One memory meter row.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::tui::packs::shared::util::{block_bar, Painter, ROLE_FG};
use ratatui::prelude::*;

use crate::tui::packs::memory::options::{LABEL_PREFIX, PCT_WIDTH};

use super::layout::meter_layout;
use super::tail::draw_tail;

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
    let layout = meter_layout(
        inner.width,
        x_end.saturating_sub(x_bar),
        used,
        total,
        free,
        free_spark,
    );
    if layout.bar_w > 0 {
        block_bar(
            painter,
            x_bar,
            y,
            layout.bar_w,
            pct,
            Style::default().fg(color),
        );
    }
    draw_tail(
        painter,
        palette,
        y,
        x_end,
        &layout.detail,
        layout.detail_w,
        layout.wide_enough,
        layout.spark_on,
        free_spark,
        charset,
        pct,
        spark_alert,
    );
    y + 1
}
