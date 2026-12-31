//! One per-interface row.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{block_bar, truncate_chars, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::NetworkInfo;

use crate::tui::packs::network::render::{BAR_MIN_WIDTH, BAR_WIDTH, NAME_WIDTH};

use super::rates::draw_rates;
use super::text::iface_text;

/// One per-interface row: name (fixed cap, bold), the activity bar scaled to
/// the fastest visible interface (colored by the faster direction), RX rate,
/// TX rate, and (wide rows) the dim cumulative totals. Every segment is
/// clipped to the row width, so rows never run into the frame.
#[allow(clippy::too_many_arguments)]
pub(super) fn iface_row(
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

    let texts = iface_text(state, net, width);
    draw_rates(
        painter, x_cursor, x_end, y, x, width, &name, &texts, rx_color, tx_color, dim, fg_color,
    );
    y + 1
}
