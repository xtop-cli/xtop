//! RAM history chart in the leftover rows.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{Painter, ROLE_DIM};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::memory::chart::legacy_chart;
use crate::tui::packs::memory::options::CHART_MIN_WIDTH;

/// Draw the RAM history chart below the rows when the box allows it.
pub(super) fn draw_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    palette: &[[u8; 3]; 16],
    charset: ChartCharset,
) {
    // --- RAM history chart in the leftover rows -----------------------------
    let leftover = (inner.y + inner.height).saturating_sub(y);
    if leftover == 0 || inner.width < CHART_MIN_WIDTH {
        return;
    }
    let history: Vec<(f64, f64)> = state.mem_history().iter().copied().collect();
    if history.len() < 2 {
        return;
    }

    if leftover >= 3 && chart::engine_charset(charset) {
        let mut painter = Painter::new(f.buffer_mut());
        let style = Style::default().fg(to_color(palette[ROLE_DIM]));
        for x in inner.x..inner.x + inner.width {
            painter.put(x, y, '─', style);
        }
    }
    let plot_h = if leftover >= 3 && chart::engine_charset(charset) {
        leftover - 1
    } else {
        leftover
    };
    let plot = Rect::new(inner.x, y + leftover - plot_h, inner.width, plot_h);
    let spec = chart::Spec {
        series: &[chart::Series {
            values: &history,
            role: None,
        }],
        y_max: 100.0,
        alert_at: state.alerts().mem_high,
    };
    let engine_drew = {
        let mut painter = Painter::new(f.buffer_mut());
        chart::draw(&mut painter, palette, plot, charset, &spec)
    };
    if !engine_drew && plot_h >= 2 {
        legacy_chart(f, state, plot, &history);
    }
}
