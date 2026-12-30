//! Summary uptime content row.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{format_uptime, truncate_chars, Painter, ROLE_DIM, ROLE_FG};
use ratatui::prelude::*;

/// The uptime content row (`Uptime 0d 7h 27m 9s`, dim label + fg value).
pub(crate) fn uptime_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    uptime: u64,
) -> u16 {
    let dim = to_color(state.theme_palette()[ROLE_DIM]);
    let fg_color = to_color(state.theme_palette()[ROLE_FG]);
    let full = format!("Uptime {}", format_uptime(uptime));
    let text = truncate_chars(&full, inner.width as usize);
    let (label, value) = match text.split_once(' ') {
        Some((l, v)) if l == "Uptime" => (l, v),
        _ => ("", text.as_str()),
    };
    painter.text(inner.x, y, label, Style::default().fg(dim));
    if !value.is_empty() {
        painter.text(
            inner.x + label.len() as u16 + 1,
            y,
            value,
            Style::default().fg(fg_color),
        );
    }
    y + 1
}
