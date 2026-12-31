//! Per-process CPU spark cell.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{gauge_gradient, Painter, ROLE_DIM};
use ratatui::prelude::*;
use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::options::Segment;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_spark(
    painter: &mut Painter,
    state: &dyn WidgetState,
    seg: &Segment,
    y: u16,
    p: &ProcessInfo,
    charset: ChartCharset,
    row_bg: Color,
    bg: Color,
    is_selected: bool,
) {
    // The per-process cpu history, oldest → newest, as a small
    // braille spark colored by usage; no history = the dim `·`
    // placeholder (the kernel only fills after ~1 tick).
    let hist = state.process_cpu_history(p.pid);
    if hist.is_empty() {
        let style = if is_selected {
            Style::default().fg(bg)
        } else {
            Style::default().fg(to_color(state.theme_palette()[ROLE_DIM]))
        };
        painter.put(seg.x, y, '·', style);
    } else {
        let alert_at = state.alerts().cpu_high;
        let cells = chart::spark_cells(charset, &hist, seg.width as usize, 100.0, |v| {
            gauge_gradient(v, alert_at)
        });
        for (i, (glyph, role)) in cells.iter().enumerate() {
            let style = Style::default()
                .fg(to_color(state.theme_palette()[*role]))
                .bg(row_bg);
            painter.put(seg.x + i as u16, y, *glyph, style);
        }
    }
}
