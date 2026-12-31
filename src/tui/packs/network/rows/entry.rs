//! Row list composition and narrow aggregate fallback.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{
    truncate_chars, Painter, ROLE_DIM, ROLE_FG, ROLE_RX, ROLE_TX,
};
use ratatui::prelude::*;
use xtop_addon_api::model::NetworkInfo;

use crate::tui::packs::network::aggregate::aggregate_lines;
use crate::tui::packs::network::render::ROWS_MIN_WIDTH;

use super::iface::iface_row;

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
