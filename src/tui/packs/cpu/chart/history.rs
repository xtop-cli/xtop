//! History area composition (divider label and plot placement).

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{Painter, ROLE_DIM};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::cpu::options::CHART_MIN_WIDTH;

use super::legacy::legacy_chart;

/// Draw the history area: a dim divider (when ≥3 leftover rows), then the
/// plot; height 1 renders the engine sparkline. Returns true when something
/// was drawn with the engine; false when the charset is `dot`/`bar` (those
/// keep the classic ratatui path) — but still true when nothing to draw.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_history_area(
    f: &mut Frame,
    state: &dyn WidgetState,
    inner: Rect,
    leftover: u16,
    charset: ChartCharset,
    series: &[chart::Series],
    alert_at: f64,
) -> bool {
    if inner.width < CHART_MIN_WIDTH {
        return false;
    }
    let start_y = inner.y + inner.height - leftover;
    if leftover >= 3 && chart::engine_charset(charset) {
        let mut painter = Painter::new(f.buffer_mut());
        let style = Style::default().fg(to_color(state.theme_palette()[ROLE_DIM]));
        // UX9.5 in-box spec: the anonymous bottom history row gets a dim
        // label on its divider (`history: cpu %`), so the box says what the
        // braille below shows; narrow rows keep the plain divider.
        const LABEL: &str = "history: cpu %";
        let label_w = LABEL.len() as u16 + 1;
        let mut x = inner.x;
        if inner.width >= label_w {
            x = painter.text(x, start_y, LABEL, style);
            x += 1;
        }
        for x in x..inner.x + inner.width {
            painter.put(x, start_y, '─', style);
        }
    }
    let plot_h = if leftover >= 3 && chart::engine_charset(charset) {
        leftover - 1
    } else {
        leftover
    };
    let plot = Rect::new(inner.x, start_y + leftover - plot_h, inner.width, plot_h);
    let spec = chart::Spec {
        series,
        y_max: 100.0,
        alert_at,
    };
    let engine_drew = {
        let mut painter = Painter::new(f.buffer_mut());
        chart::draw(&mut painter, state.theme_palette(), plot, charset, &spec)
    };
    if !engine_drew && plot_h >= 2 {
        legacy_chart(f, state, plot, series);
    }
    true
}
