//! Wide device rows with rate bars.

use crate::tui::packs::shared::util::{block_bar, truncate_chars, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::DiskIOInfo;

#[allow(clippy::too_many_arguments)]
pub(super) fn device_row_wide(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    d: &DiskIOInfo,
    max_read: f64,
    max_write: f64,
    spaced: &str,
    w_text: &str,
    rx: Color,
    tx: Color,
    dim: Color,
    fg_color: Color,
) -> u16 {
    let x = inner.x;
    // name | R rate | W rate | bars (read + write, own scales).
    let label_w = 10u16.min(inner.width);
    painter.text(
        x,
        y,
        &truncate_chars(&d.name, label_w as usize),
        Style::default().fg(fg_color),
    );
    let x_cursor = x + label_w + 1;
    painter.text(x_cursor, y, "R ", Style::default().fg(dim));
    painter.text(x_cursor + 2, y, spaced, Style::default().fg(rx));
    let x_w = x_cursor + 2 + spaced.len() as u16 + 2;
    painter.text(x_w, y, "W ", Style::default().fg(dim));
    painter.text(x_w + 2, y, w_text, Style::default().fg(tx));
    let x_bars = x_w + 2 + w_text.len() as u16 + 2;
    let bar_w = (inner.x + inner.width).saturating_sub(x_bars);
    if bar_w >= 9 {
        block_bar(
            painter,
            x_bars,
            y,
            bar_w / 2,
            d.read_speed / max_read * 100.0,
            Style::default().fg(rx),
        );
        block_bar(
            painter,
            x_bars + bar_w / 2 + 1,
            y,
            bar_w - bar_w / 2 - 1,
            d.write_speed / max_write * 100.0,
            Style::default().fg(tx),
        );
    }
    y + 1
}
