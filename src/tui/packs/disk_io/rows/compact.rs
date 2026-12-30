//! Compact device rows without bars.

use crate::tui::packs::shared::util::{truncate_chars, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::DiskIOInfo;

#[allow(clippy::too_many_arguments)]
pub(super) fn device_row_compact(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    d: &DiskIOInfo,
    spaced: &str,
    w_text: &str,
    rx: Color,
    tx: Color,
    dim: Color,
    fg_color: Color,
) -> u16 {
    let x = inner.x;
    // Compact: name R rate W rate. The name yields space first; when
    // even a 1-char name would overflow, the whole row is truncated.
    let required = 6 + spaced.len() as u16 + w_text.len() as u16; // seps + labels
    let label_w = inner.width.saturating_sub(required).max(1);
    if label_w + required <= inner.width {
        painter.text(
            x,
            y,
            &truncate_chars(&d.name, label_w as usize),
            Style::default().fg(fg_color),
        );
        let x_cursor = x + label_w + 1;
        painter.text(x_cursor, y, "R ", Style::default().fg(dim));
        painter.text(x_cursor + 2, y, spaced, Style::default().fg(rx));
        let x_w = x_cursor + 2 + spaced.len() as u16 + 1;
        painter.text(x_w, y, "W ", Style::default().fg(dim));
        painter.text(x_w + 2, y, w_text, Style::default().fg(tx));
    } else {
        painter.text(
            x,
            y,
            &truncate_chars(
                &format!("{} R {} W {}", d.name, spaced, w_text),
                inner.width as usize,
            ),
            Style::default().fg(fg_color),
        );
    }
    y + 1
}
