//! Load line and load-history fill composition.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{Painter, ROLE_DIM, ROLE_GOOD};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::sensors::render::CHART_MIN_WIDTH;

use super::legacy::legacy_chart;
use super::load::load_line;

/// Fill the rows below the content: a load-average line, then the load
/// history chart when rows remain and the data exists.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_fill(
    f: &mut Frame,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    charset: ChartCharset,
    load_hist: &[(f64, f64)],
    cores: f64,
) {
    let Some(snap) = state.snapshot() else {
        return;
    };
    let cursor = {
        let mut painter = Painter::new(f.buffer_mut());
        let mut cursor = y;
        if cursor < inner.y + inner.height {
            cursor = load_line(
                &mut painter,
                state,
                inner,
                cursor,
                snap.load_avg.one,
                snap.load_avg.five,
                snap.load_avg.fifteen,
                cores,
            );
        }
        cursor
    };

    let leftover = (inner.y + inner.height).saturating_sub(cursor);
    if leftover >= 2 && load_hist.len() >= 2 && inner.width >= CHART_MIN_WIDTH {
        let y0 = inner.y + inner.height - leftover;
        let engine = chart::engine_charset(charset);
        if leftover >= 3 && engine {
            let mut painter = Painter::new(f.buffer_mut());
            let style = Style::default().fg(to_color(state.theme_palette()[ROLE_DIM]));
            for x in inner.x..inner.x + inner.width {
                painter.put(x, y0, '─', style);
            }
        }
        let plot_h = if leftover >= 3 && engine {
            leftover - 1
        } else {
            leftover
        };
        let plot = Rect::new(inner.x, y0 + leftover - plot_h, inner.width, plot_h);
        // Auto-scaled to the window peak with 20% headroom (trend),
        // good-role colored — same scale semantics as the summary widget's
        // load chart. Headroom keeps a constant-at-peak series from
        // saturating the top row.
        let peak = load_hist
            .iter()
            .map(|&(_, v)| v)
            .fold(0.0_f64, f64::max)
            .max(0.01);
        let spec = chart::Spec {
            series: &[chart::Series {
                values: load_hist,
                role: Some(ROLE_GOOD),
            }],
            y_max: peak * 1.2 + 0.01,
            alert_at: 100.0,
        };
        let engine_drew = {
            let mut painter = Painter::new(f.buffer_mut());
            chart::draw(&mut painter, state.theme_palette(), plot, charset, &spec)
        };
        if !engine_drew && plot_h >= 2 {
            legacy_chart(f, state, plot, load_hist, cores);
        }
    }
}
