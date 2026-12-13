//! Load-history chart, inline sparkline and the classic chart fallback.

use crate::core::render::glyph::{marker_for, to_color, ChartCharset};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{Painter, ROLE_DIM, ROLE_GOOD};
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

use crate::tui::packs::summary::render::CHART_MIN_WIDTH;

/// Draw the load-average history chart into the leftover rows
/// (auto-scaled trend; see the caller docs).
pub(crate) fn draw_load_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    inner: Rect,
    leftover: u16,
    charset: ChartCharset,
    load_hist: &[(f64, f64)],
) {
    if inner.width < CHART_MIN_WIDTH {
        return;
    }
    let y = inner.y + inner.height - leftover;
    let engine = chart::engine_charset(charset);
    if leftover >= 3 && engine {
        let mut painter = Painter::new(f.buffer_mut());
        let style = Style::default().fg(to_color(state.theme_palette()[ROLE_DIM]));
        for x in inner.x..inner.x + inner.width {
            painter.put(x, y, '─', style);
        }
    }
    let plot_h = if leftover >= 3 && engine {
        leftover - 1
    } else {
        leftover
    };
    let plot = Rect::new(inner.x, y + leftover - plot_h, inner.width, plot_h);
    // The load chart is a *trend*: auto-scaled to the visible window peak
    // (the same scale the inline sparkline uses), so the braille fills the
    // plot at any load level; uniform good-role color (heat thresholds make
    // no sense against a moving ceiling).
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
        legacy_chart(f, state, plot, load_hist, peak);
    }
}

/// Classic ratatui chart path for the `dot`/`bar` charsets.
fn legacy_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    area: Rect,
    history: &[(f64, f64)],
    y_max: f64,
) {
    let palette = state.theme_palette();
    let dataset = Dataset::default()
        .name("Load")
        .marker(marker_for(state.charset("summary")))
        .graph_type(GraphType::Line)
        .style(Style::default().fg(to_color(palette[ROLE_GOOD])))
        .data(history);
    crate::tui::packs::shared::chart::legacy_chart(
        f,
        area,
        vec![dataset],
        crate::tui::packs::shared::util::x_bounds(history),
        [0.0, y_max],
        vec!["0".into(), format!("{y_max:.1}")],
        to_color(palette[ROLE_DIM]),
    );
}

/// Trailing mini block-ramp sparkline of the load history on the load row
/// (auto-scaled to the visible window peak; fixed `good` color).
pub(crate) fn sparkline(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    inner: Rect,
    y: u16,
    load_hist: &[(f64, f64)],
    width: u16,
) {
    let peak = load_hist.iter().map(|&(_, v)| v).fold(0.0_f64, f64::max);
    if peak <= 0.0 || width < 2 {
        return;
    }
    let area = Rect::new(inner.x + inner.width - width, y, width, 1);
    let spec = chart::Spec {
        series: &[chart::Series {
            values: load_hist,
            role: Some(ROLE_GOOD),
        }],
        y_max: peak * 1.2 + 0.01,
        alert_at: 100.0,
    };
    chart::draw(painter, palette, area, ChartCharset::Braille, &spec);
}
