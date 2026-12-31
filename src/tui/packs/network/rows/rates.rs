//! Per-interface rates, totals tail and narrow fallback painting.

use crate::tui::packs::shared::util::{truncate_chars, Painter};
use ratatui::prelude::*;

use super::text::IfaceTexts;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_rates(
    painter: &mut Painter,
    x_cursor: u16,
    x_end: u16,
    y: u16,
    x: u16,
    width: u16,
    name: &str,
    texts: &IfaceTexts,
    rx_color: Color,
    tx_color: Color,
    dim: Color,
    fg_color: Color,
) {
    // RX then TX rate; the totals tail appears only when it fully fits.
    let room = (x_end).saturating_sub(x_cursor) as usize;
    if !texts.tail.is_empty() && texts.body.len() + texts.tail.len() <= room {
        painter.text(x_cursor, y, "RX ", Style::default().fg(dim));
        painter.text(
            x_cursor + 3,
            y,
            &texts.rx_text,
            Style::default().fg(rx_color),
        );
        let tx_at = x_cursor + 3 + texts.rx_text.len() as u16 + 2;
        painter.text(tx_at, y, "TX ", Style::default().fg(dim));
        painter.text(tx_at + 3, y, &texts.tx_text, Style::default().fg(tx_color));
        painter.text(
            tx_at + 3 + texts.tx_text.len() as u16 + 2,
            y,
            texts.tail.trim_start(),
            Style::default().fg(dim),
        );
    } else if texts.body.len() <= room {
        painter.text(x_cursor, y, "RX ", Style::default().fg(dim));
        painter.text(
            x_cursor + 3,
            y,
            &texts.rx_text,
            Style::default().fg(rx_color),
        );
        let tx_at = x_cursor + 3 + texts.rx_text.len() as u16 + 2;
        painter.text(tx_at, y, "TX ", Style::default().fg(dim));
        painter.text(tx_at + 3, y, &texts.tx_text, Style::default().fg(tx_color));
    } else {
        // Rates do not fit after the name: shrink the name, then truncate.
        let line = format!("{name}  {}", texts.body);
        painter.text(
            x,
            y,
            &truncate_chars(&line, width as usize),
            Style::default().fg(fg_color),
        );
    }
}
