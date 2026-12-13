//! Load line and load-history fill below the temperature grid.

use crate::core::render::glyph::{marker_for, to_color, ChartCharset};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{
    gauge_gradient, truncate_chars, Painter, ROLE_DIM, ROLE_FG, ROLE_GOOD,
};
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

use crate::tui::packs::sensors::render::CHART_MIN_WIDTH;

/// Fill the rows below the content: a load-average line, then the load
/// history chart when rows remain and the data exists.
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
            let palette = state.theme_palette();
            let dataset = Dataset::default()
                .name("Load")
                .marker(marker_for(state.charset("sensors")))
                .graph_type(GraphType::Line)
                .style(Style::default().fg(to_color(palette[2])))
                .data(load_hist);
            crate::tui::packs::shared::chart::legacy_chart(
                f,
                plot,
                vec![dataset],
                crate::tui::packs::shared::util::x_bounds(load_hist),
                [0.0, cores],
                vec!["0".into(), format!("{cores:.1}")],
                to_color(palette[ROLE_DIM]),
            );
        }
    }
}

/// `Load a b c` line with values colored by their share of the logical
/// cores (single line, truncated).
#[allow(clippy::too_many_arguments)]
fn load_line(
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
