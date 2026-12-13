//! Aggregate RX/TX lines over the selected interfaces.

use crate::core::plugin_contract::model::NetworkInfo;
use crate::tui::packs::shared::util::{format_bytes_short, format_rate, truncate_chars, Painter};
use ratatui::prelude::*;

/// One aggregate RX/TX summary line pair over `selected` (`RX rate tot
/// bytes` / `TX …`), each line single-line and truncated; `max_lines` caps
/// the drawn lines. Returns the y below the last drawn line.
#[allow(clippy::too_many_arguments)]
pub(crate) fn aggregate_lines(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    selected: &[&NetworkInfo],
    rx_color: Color,
    tx_color: Color,
    fg_color: Color,
    max_lines: u16,
) -> u16 {
    let (total_rx_speed, total_tx_speed, total_rx, total_tx) = aggregate(selected);
    let mut cursor = y;
    for (label, speed, bytes, color) in [
        ("RX ", total_rx_speed, total_rx, rx_color),
        ("TX ", total_tx_speed, total_tx, tx_color),
    ] {
        if cursor >= inner.y + inner.height || cursor - y >= max_lines {
            break;
        }
        let line = format!("{}  tot {}", format_rate(speed), format_bytes_short(bytes));
        painter.text(
            inner.x,
            cursor,
            label,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        );
        painter.text(
            inner.x + 3,
            cursor,
            &truncate_chars(&line, inner.width.saturating_sub(3) as usize),
            Style::default().fg(fg_color),
        );
        cursor += 1;
    }
    cursor
}

/// Aggregate RX/TX rates and cumulative bytes over the selection.
pub(crate) fn aggregate(networks: &[&NetworkInfo]) -> (f64, f64, u64, u64) {
    let mut rx_speed = 0.0;
    let mut tx_speed = 0.0;
    let mut rx = 0u64;
    let mut tx = 0u64;
    for n in networks {
        rx_speed += n.rx_speed;
        tx_speed += n.tx_speed;
        rx += n.received;
        tx += n.transmitted;
    }
    (rx_speed, tx_speed, rx, tx)
}
