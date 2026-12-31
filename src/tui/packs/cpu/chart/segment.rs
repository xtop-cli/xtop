//! One `label value` token plus its colored share portion.

use crate::tui::packs::shared::util::{block_bar, Painter};
use ratatui::prelude::*;

/// One `label value` token plus its colored share portion on the unified
/// row (the label is dim, the value and the share carry the segment ramp
/// color); returns the cursor just past the drawn cells.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_token_segment(
    painter: &mut Painter,
    dim: Color,
    inner: Rect,
    y: u16,
    x: u16,
    end: u16,
    label: &str,
    value: &str,
    color: Color,
    share_pct: f64,
    chunk: u16,
) -> u16 {
    let mut cursor = x;
    if cursor > inner.x {
        cursor += 2; // segment gap
    }
    if cursor >= end {
        return cursor;
    }
    cursor = painter.text(cursor, y, label, Style::default().fg(dim));
    if cursor >= end {
        return cursor;
    }
    cursor = painter.text(
        cursor,
        y,
        value,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    );
    if chunk > 0 && cursor < end {
        let bar_w = chunk.min(end.saturating_sub(cursor));
        block_bar(
            painter,
            cursor,
            y,
            bar_w,
            share_pct,
            Style::default().fg(color),
        );
        cursor += bar_w;
    }
    cursor
}
