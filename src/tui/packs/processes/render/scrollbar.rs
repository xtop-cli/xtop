//! Processes right-edge scrollbar.

use crate::tui::packs::shared::util::Painter;
use ratatui::prelude::*;

pub(super) fn draw_scrollbar(
    painter: &mut Painter,
    inner: Rect,
    start: usize,
    n: usize,
    view_h: u16,
    accent: Color,
    dim: Color,
) {
    // --- right-edge scrollbar when windowed ----------------------------------
    let track_x = inner.x + inner.width - 1;
    let view_h_usize = view_h as usize;
    let top = (start * view_h_usize) / n;
    let bottom = ((start + view_h_usize).min(n) * view_h_usize) / n;
    for row in 0..view_h {
        let y = inner.y + 1 + row;
        if row as usize >= top && row as usize <= bottom {
            painter.put(track_x, y, '█', Style::default().fg(accent));
        } else {
            painter.put(track_x, y, '│', Style::default().fg(dim));
        }
    }
}
