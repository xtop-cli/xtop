//! Summary widget entry point and content composition.

use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::util::{
    draw_frame, format_used_over_total, resolved_charset, Painter,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::summary::charts::{draw_load_chart, sparkline};
use crate::tui::packs::summary::rows::{cpu_avg, gauge_row, load_row, procs_row, uptime_row};

/// The load chart below the content rows needs at least this inner width.
pub(crate) const CHART_MIN_WIDTH: u16 = 12;
/// Percent cell width (right-aligned `100%`).
pub(crate) const PCT_WIDTH: u16 = 4;
/// The inline sparkline needs this many spare columns on the load row.
const SPARK_MIN_SPARE: u16 = 8;
/// Content rows: Load, CPU, Mem, Procs, Uptime.
const CONTENT_ROWS: u16 = 5;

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
    {
        let mut painter = Painter::new(f.buffer_mut());
        let mut y = inner.y;
        for row in 0..content_rows {
            y = match row {
                0 => load_row(
                    &mut painter,
                    state,
                    inner,
                    y,
                    snap.load_avg.one,
                    snap.load_avg.five,
                    snap.load_avg.fifteen,
                    cores,
                ),
                1 => gauge_row(
                    &mut painter,
                    state,
                    inner,
                    y,
                    "CPU",
                    cpu_avg(snap),
                    None,
                    state.alerts().cpu_high,
                    Some(&format!("{cores:.0}c")),
                ),
                2 => {
                    let detail = (snap.memory.total > 0)
                        .then(|| format_used_over_total(snap.memory.used, snap.memory.total));
                    gauge_row(
                        &mut painter,
                        state,
                        inner,
                        y,
                        "Mem",
                        snap.memory.percent,
                        detail.as_deref(),
                        state.alerts().mem_high,
                        None,
                    )
                }
                3 => procs_row(&mut painter, state, inner, y, &snap.processes),
                _ => uptime_row(&mut painter, state, inner, y, snap.uptime),
            };
        }
    }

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
