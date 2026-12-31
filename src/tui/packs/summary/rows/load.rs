//! Summary load-average content row.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{gauge_gradient, truncate_chars, Painter, ROLE_FG};
use ratatui::prelude::*;

/// The load-average content row: `Load` label, then the three values
/// colored by their share of the logical cores. Single line; the trailing
/// area is left for the inline sparkline.
#[allow(clippy::too_many_arguments)]
pub(crate) fn load_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    one: f64,
    five: f64,
    fifteen: f64,
    cores: f64,
) -> u16 {
    painter.text(
        inner.x,
        y,
        "Load",
        Style::default()
            .fg(to_color(state.theme_palette()[ROLE_FG]))
            .add_modifier(Modifier::BOLD),
    );
    let mut x = inner.x + 5;
    if ![one, five, fifteen].iter().all(|val| val.is_finite()) {
        if inner.x + inner.width > x {
            painter.text(
                x,
                y,
                "n/a",
                Style::default()
                    .fg(to_color(state.theme_palette()[ROLE_FG]))
                    .add_modifier(Modifier::BOLD),
            );
        }
        return y + 1;
    }
    for (i, val) in [one, five, fifteen].iter().enumerate() {
        if i > 0 {
            painter.put(x, y, ' ', Style::default());
            x += 1;
        }
        let pct = val / cores * 100.0;
        let role = gauge_gradient(pct, state.alerts().cpu_high);
        let text = format!("{val:.2}");
        let room = (inner.x + inner.width).saturating_sub(x);
        if room > 0 {
            let text = truncate_chars(&text, room as usize);
            painter.text(
                x,
                y,
                &text,
                Style::default()
                    .fg(to_color(state.theme_palette()[role]))
                    .add_modifier(Modifier::BOLD),
            );
            x += text.len() as u16;
        }
    }
    y + 1
}
