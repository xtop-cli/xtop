//! Summary widget render entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{draw_frame, resolved_charset, Painter};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::summary::charts::{draw_load_chart, sparkline};

use super::content::draw_content_rows;
use super::layout::{CHART_MIN_WIDTH, CONTENT_ROWS, SPARK_MIN_SPARE};

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());

    let inner = draw_frame(f, state, "summary", opts, "Summary", fg, bg, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    let Some(snap) = state.snapshot() else {
        return;
    };

    let palette = state.theme_palette();
    let cores = state.logical_core_count().max(1) as f64;
    let load_hist: Vec<(f64, f64)> = state.load_history().iter().copied().collect();
    let charset = resolved_charset(state, "summary", opts);

    // --- content rows (each a single logical line, clipped at the bottom) --
    let content_rows = CONTENT_ROWS.min(inner.height);
    draw_content_rows(f, state, inner, content_rows, snap, cores);

    // --- leftover rows: the load-average history chart ---------------------
    let leftover = (inner.y + inner.height).saturating_sub(inner.y + content_rows);
    if leftover == 0 {
        return;
    }
    if leftover >= 2 && load_hist.len() >= 2 && inner.width >= CHART_MIN_WIDTH {
        draw_load_chart(f, state, inner, leftover, charset, &load_hist);
        return;
    }
    // Not enough leftover rows for the chart: the load row carries the mini
    // sparkline instead (painted right of the load values).
    if load_hist.len() >= 2 {
        let used = 5 + 3 * 4 + 2; // "Load " + three `0.00` values with gaps
        let spare = inner.width.saturating_sub(used);
        if spare >= SPARK_MIN_SPARE {
            let mut painter = Painter::new(f.buffer_mut());
            sparkline(
                &mut painter,
                palette,
                inner,
                inner.y,
                &load_hist,
                spare.min(24),
            );
        }
    }
}
