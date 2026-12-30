//! Disk block used and available bars.

use crate::tui::packs::shared::util::{block_bar, Painter};
use ratatui::prelude::*;

/// Bars: `U` (used) when the block has >= 2 rows, `A` (available) with a
/// third row. Spare rows repeat nothing (no capacity history exists); the
/// block simply ends.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_bars(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    rows_h: u16,
    pct: f64,
    color: Color,
    avail_pct: f64,
    avail_color: Color,
    dim: Color,
) {
    if rows_h >= 2 {
        let bar_w = inner.width.saturating_sub(2);
        painter.text(inner.x, y + 1, "U", Style::default().fg(dim));
        painter.text(inner.x + 1, y + 1, " ", Style::default().fg(dim));
        block_bar(
            painter,
            inner.x + 2,
            y + 1,
            bar_w,
            pct,
            Style::default().fg(color),
        );
    }
    if rows_h >= 3 {
        let bar_w = inner.width.saturating_sub(2);
        painter.text(inner.x, y + 2, "A", Style::default().fg(dim));
        painter.text(inner.x + 1, y + 2, " ", Style::default().fg(dim));
        block_bar(
            painter,
            inner.x + 2,
            y + 2,
            bar_w,
            avail_pct,
            Style::default().fg(avail_color),
        );
    }
}
