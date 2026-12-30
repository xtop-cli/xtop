//! Summary gauge content row.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{
    block_bar, gauge_gradient, Painter, ROLE_ALERT, ROLE_DIM, ROLE_FG,
};
use ratatui::prelude::*;

use crate::tui::packs::summary::render::PCT_WIDTH;

use super::gauge_tail::draw_tail;

/// One gauge content row: bold label, right-aligned percent cell, gradient
/// bar to the row end (or up to a right-aligned detail/tail when the bar
/// keeps at least six cells).
#[allow(clippy::too_many_arguments)]
pub(crate) fn gauge_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    label: &str,
    pct: f64,
    detail: Option<&str>,
    alert_at: f64,
    tail: Option<&str>,
) -> u16 {
    let palette = state.theme_palette();
    let role = if pct > alert_at {
        ROLE_ALERT
    } else {
        gauge_gradient(pct, alert_at)
    };
    let color = to_color(palette[role]);
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);

    painter.text(
        inner.x,
        y,
        label,
        Style::default().fg(fg_color).add_modifier(Modifier::BOLD),
    );
    let pct_text = format!("{:.0}%", pct);
    let x_pct = inner.x + label.len() as u16 + 1 + PCT_WIDTH.saturating_sub(pct_text.len() as u16);
    painter.text(
        x_pct,
        y,
        &pct_text,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    );

    let bar_x = inner.x + label.len() as u16 + 1 + PCT_WIDTH + 1;
    let end = draw_tail(
        painter,
        y,
        bar_x,
        inner.x + inner.width,
        detail,
        tail,
        dim,
        fg_color,
    );
    let bar_w = end.saturating_sub(bar_x);
    if bar_w > 0 && pct > 0.0 {
        block_bar(
            painter,
            bar_x,
            y,
            bar_w,
            pct.clamp(0.0, 100.0),
            Style::default().fg(color),
        );
    }
    y + 1
}
