//! Per-interface rows and the narrow aggregate fallback.

use crate::core::plugin_contract::model::NetworkInfo;
use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::util::{
    block_bar, format_bytes_short, format_rate, truncate_chars, Painter, ROLE_DIM, ROLE_FG,
    ROLE_RX, ROLE_TX,
};
use ratatui::prelude::*;

use crate::tui::packs::network::aggregate::aggregate_lines;
use crate::tui::packs::network::render::{
    BAR_MIN_WIDTH, BAR_WIDTH, NAME_WIDTH, ROWS_MIN_WIDTH, TOT_MIN_WIDTH,
};

/// The row area: per-interface rows at/above `ROWS_MIN_WIDTH` (a `+N more`
/// dim hint replaces the tail when the list overflows), aggregate RX/TX
/// lines below it. Rows start at `inner.y`; returns the row just below the
/// last painted line so the caller can place the chart.
pub(crate) fn draw_rows(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    selected: &[&NetworkInfo],
    chart_reserve: u16,
) -> u16 {
    let palette = state.theme_palette();
    let rx_color = to_color(palette[ROLE_RX]);
    let tx_color = to_color(palette[ROLE_TX]);
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);
    let mut y = inner.y;
    let x_end = inner.x + inner.width;

    if inner.width >= ROWS_MIN_WIDTH {
        let max_rate = selected
            .iter()
            .map(|n| n.rx_speed.max(n.tx_speed))
            .fold(0.0_f64, f64::max)
            .max(1.0);
        let rows_cap = inner
            .height
            .saturating_sub(chart_reserve)
            .min(selected.len() as u16);
        let mut shown = 0;
        for net in selected.iter().take(rows_cap as usize) {
            y = iface_row(
                painter, state, inner, y, x_end, net, max_rate, rx_color, tx_color, dim, fg_color,
            );
            shown += 1;
        }
        if (shown as usize) < selected.len() && y < inner.y + inner.height {
            painter.text(
                inner.x,
                y,
                &truncate_chars(
                    &format!("… +{} more", selected.len() - shown as usize),
                    inner.width as usize,
                ),
                Style::default().fg(dim),
            );
            y += 1;
        }
    } else {
        // Narrow: two aggregate lines over the selection.
        y = aggregate_lines(painter, inner, y, selected, rx_color, tx_color, fg_color, 2);
    }
    y
}

/// One per-interface row: name (fixed cap, bold), the activity bar scaled to
/// the fastest visible interface (colored by the faster direction), RX rate,
/// TX rate, and (wide rows) the dim cumulative totals. Every segment is
/// clipped to the row width, so rows never run into the frame.
#[allow(clippy::too_many_arguments)]
fn iface_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    x_end: u16,
    net: &NetworkInfo,
    max_rate: f64,
    rx_color: Color,
    tx_color: Color,
    dim: Color,
    fg_color: Color,
) -> u16 {
    let x = inner.x;
    let width = inner.width;
    let mut x_cursor = x;
    // Name column (left, fixed cap).
    let name = truncate_chars(&net.name, NAME_WIDTH);
    painter.text(
        x_cursor,
        y,
        &format!("{name:<8}"),
        Style::default().fg(fg_color).add_modifier(Modifier::BOLD),
    );
    x_cursor += NAME_WIDTH as u16 + 1;

    if width >= BAR_MIN_WIDTH {
        let pct = net.rx_speed.max(net.tx_speed) / max_rate * 100.0;
        let dominant = if net.rx_speed >= net.tx_speed {
            rx_color
        } else {
            tx_color
        };
        block_bar(
            painter,
            x_cursor,
            y,
            BAR_WIDTH,
            pct,
            Style::default().fg(dominant),
        );
        x_cursor += BAR_WIDTH + 1;
    }

    // RX then TX rate; the totals tail appears only when it fully fits.
    let rx_text = format_rate(net.rx_speed);
    let tx_text = format_rate(net.tx_speed);
    let tot = if width >= TOT_MIN_WIDTH {
        format!(
            "tot {} / {}",
            format_bytes_short(net.received),
            format_bytes_short(net.transmitted)
        )
    } else {
        String::new()
    };
    let body = format!("RX {rx_text}  TX {tx_text}");
    // Extended sinf wireless data: SSID and signal when the interface is
    // wireless. Only drawn when it fully fits after the rates/totals.
    let wireless = state
        .snapshot()
        .and_then(|snapshot| {
            snapshot
                .details
                .networks
                .iter()
                .find(|details| details.name == net.name)
        })
        .and_then(|details| details.wireless.as_ref())
        .map(|wireless| {
            let ssid = wireless.ssid.as_deref().unwrap_or("?");
            match wireless.signal_dbm {
                Some(signal) => format!("{ssid} {signal}dBm"),
                None => ssid.to_string(),
            }
        })
        .unwrap_or_default();
    let mut tail = String::new();
    if !tot.is_empty() {
        tail.push_str("  ");
        tail.push_str(&tot);
    }
    if !wireless.is_empty() {
        tail.push_str("  ");
        tail.push_str(&wireless);
    }
    let room = (x_end).saturating_sub(x_cursor) as usize;
    if !tail.is_empty() && body.len() + tail.len() <= room {
        painter.text(x_cursor, y, "RX ", Style::default().fg(dim));
        painter.text(x_cursor + 3, y, &rx_text, Style::default().fg(rx_color));
        let tx_at = x_cursor + 3 + rx_text.len() as u16 + 2;
        painter.text(tx_at, y, "TX ", Style::default().fg(dim));
        painter.text(tx_at + 3, y, &tx_text, Style::default().fg(tx_color));
        painter.text(
            tx_at + 3 + tx_text.len() as u16 + 2,
            y,
            tail.trim_start(),
            Style::default().fg(dim),
        );
    } else if body.len() <= room {
        painter.text(x_cursor, y, "RX ", Style::default().fg(dim));
        painter.text(x_cursor + 3, y, &rx_text, Style::default().fg(rx_color));
        let tx_at = x_cursor + 3 + rx_text.len() as u16 + 2;
        painter.text(tx_at, y, "TX ", Style::default().fg(dim));
        painter.text(tx_at + 3, y, &tx_text, Style::default().fg(tx_color));
    } else {
        // Rates do not fit after the name: shrink the name, then truncate.
        let line = format!("{name}  {body}");
        painter.text(
            x,
            y,
            &truncate_chars(&line, width as usize),
            Style::default().fg(fg_color),
        );
    }
    y + 1
}
