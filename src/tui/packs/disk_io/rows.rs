//! Per-device read/write rows.

use crate::tui::packs::shared::util::{block_bar, format_rate, truncate_chars, Painter};
use ratatui::prelude::*;

use crate::tui::packs::disk_io::render::{BAR_WIDTH_MIN, COMPACT_MAX};

/// One device row (`name R rate W rate` + rate bars on wide rows), clipped
/// to the row width; returns the y below the drawn line.
#[allow(clippy::too_many_arguments)]
pub(crate) fn device_row(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    d: &crate::core::plugin_contract::model::DiskIOInfo,
    max_read: f64,
    max_write: f64,
    rx: Color,
    tx: Color,
    dim: Color,
    fg_color: Color,
) -> u16 {
    let x = inner.x;
    let compact = inner.width < COMPACT_MAX;
    let spaced = if compact {
        format_rate(d.read_speed).replace(' ', "")
    } else {
        format_rate(d.read_speed)
    };
    let w_text = if compact {
        format_rate(d.write_speed).replace(' ', "")
    } else {
        format_rate(d.write_speed)
    };

    if inner.width >= BAR_WIDTH_MIN {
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
        painter.text(x_cursor + 2, y, &spaced, Style::default().fg(rx));
        let x_w = x_cursor + 2 + spaced.len() as u16 + 2;
        painter.text(x_w, y, "W ", Style::default().fg(dim));
        painter.text(x_w + 2, y, &w_text, Style::default().fg(tx));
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
        return y + 1;
    }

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
        painter.text(x_cursor + 2, y, &spaced, Style::default().fg(rx));
        let x_w = x_cursor + 2 + spaced.len() as u16 + 1;
        painter.text(x_w, y, "W ", Style::default().fg(dim));
        painter.text(x_w + 2, y, &w_text, Style::default().fg(tx));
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
