//! Unified usage/temp/power row, history plot and the classic chart path.

use crate::core::render::glyph::{marker_for, to_color, ChartCharset};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{
    block_bar, format_watts, gauge_gradient, temp_color, Painter, ROLE_DIM, TEMP_HOT_C,
};
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

use crate::tui::packs::cpu::options::{CHART_MIN_WIDTH, POWER_ALERT_AT, POWER_MAX_W};
/// The unified usage + temperature + power row (UX9.5): word tokens with
/// their real values interleaved with colored bar portions, all on one
/// line — the row is its own legend (usage / temp / power). Segments only
/// appear for data that is `Some`: the temp segment needs at least one
/// per-core temperature, the power segment the package RAPL readout. When
/// only the usage exists the row is the classic average bar.
///
/// Every portion is an honest share: the usage fill is `avg`% of its chunk,
/// the temp fill `t / 80°C`, the power fill `w / POWER_MAX_W`; the colors
/// are the gauge gradient (usage), the temperature ramp (temp) and the
/// power gauge ramp. Nothing is drawn when the widget only has usage —
/// that is the classic average bar — and the row never paints empty
/// garbage beyond the last portion.
#[allow(clippy::too_many_arguments)]
pub(crate) fn unified_bar_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    avg: f64,
    max_temp: Option<f32>,
    power: Option<f64>,
) {
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);
    let width = inner.width;

    let usage_color = to_color(palette[gauge_gradient(avg, state.alerts().cpu_high)]);
    let temp = max_temp.map(|t| {
        let pct = (t / TEMP_HOT_C * 100.0).clamp(0.0, 100.0) as f64;
        (t, temp_color(palette, t), pct)
    });
    let power = power.map(|w| {
        let pct = (w / POWER_MAX_W * 100.0).clamp(0.0, 100.0);
        (
            w,
            to_color(palette[gauge_gradient(pct, POWER_ALERT_AT)]),
            pct,
        )
    });

    // Classic average bar when the temp/power data does not exist: the row
    // never turns into a fabricated multi-segment gauge.
    if temp.is_none() && power.is_none() {
        let label = format!("Avg: {avg:.0}%");
        painter.text(
            inner.x,
            y,
            &label,
            Style::default()
                .fg(usage_color)
                .add_modifier(Modifier::BOLD),
        );
        let bar_x = inner.x + label.len() as u16 + 1;
        let bar_w = (inner.x + inner.width).saturating_sub(bar_x);
        if bar_w > 0 && avg > 0.0 {
            block_bar(
                painter,
                bar_x,
                y,
                bar_w,
                avg,
                Style::default().fg(usage_color),
            );
        }
        return;
    }

    // Segment chunks adapt to the row width; below the minimum the row is
    // plain text (truncated by the painter at the frame edge).
    let chunk = if width >= 66 {
        8
    } else if width >= 50 {
        6
    } else if width >= 38 {
        4
    } else {
        0
    };
    let mut x = inner.x;
    let end = inner.x + inner.width;

    // usage segment
    x = draw_token_segment(
        painter,
        dim,
        inner,
        y,
        x,
        end,
        "usage",
        &format!("{avg:.0}%"),
        usage_color,
        avg,
        chunk,
    );
    // temp segment (only when a per-core temperature exists)
    if let Some((t, color, pct)) = temp {
        x = draw_token_segment(
            painter,
            dim,
            inner,
            y,
            x,
            end,
            "temp",
            &format!("{t:.0}°"),
            color,
            pct,
            chunk,
        );
    }
    // power segment (only when the kernel reports a package power)
    if let Some((w, color, pct)) = power {
        draw_token_segment(
            painter,
            dim,
            inner,
            y,
            x,
            end,
            "power",
            &format!("{}W", format_watts(w)),
            color,
            pct,
            chunk,
        );
    }
}

/// One `label value` token plus its colored share portion on the unified
/// row (the label is dim, the value and the share carry the segment ramp
/// color); returns the cursor just past the drawn cells.
#[allow(clippy::too_many_arguments)]
fn draw_token_segment(
    painter: &mut Painter,
    dim: Color,
    inner: Rect,
    y: u16,
    x: u16,
    end: u16,
    label: &str,
    value: &str,
    color: Color,
    share_pct: f64,
    chunk: u16,
) -> u16 {
    let mut cursor = x;
    if cursor > inner.x {
        cursor += 2; // segment gap
    }
    if cursor >= end {
        return cursor;
    }
    cursor = painter.text(cursor, y, label, Style::default().fg(dim));
    if cursor >= end {
        return cursor;
    }
    cursor = painter.text(
        cursor,
        y,
        value,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    );
    if chunk > 0 && cursor < end {
        let bar_w = chunk.min(end.saturating_sub(cursor));
        block_bar(
            painter,
            cursor,
            y,
            bar_w,
            share_pct,
            Style::default().fg(color),
        );
        cursor += bar_w;
    }
    cursor
}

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

/// Classic ratatui chart used by the `dot`/`bar` charsets (marker_for stays
/// meaningful there); series keep their role colors.
fn legacy_chart(f: &mut Frame, state: &dyn WidgetState, area: Rect, series: &[chart::Series]) {
    let Some(first) = series.first() else {
        return;
    };
    let palette = state.theme_palette();
    let datasets: Vec<Dataset> = series
        .iter()
        .map(|s| {
            let color_idx = s
                .role
                .unwrap_or(crate::tui::packs::shared::util::ROLE_ALERT);
            Dataset::default()
                .marker(marker_for(state.charset("cpu")))
                .graph_type(GraphType::Line)
                .style(Style::default().fg(to_color(palette[color_idx])))
                .data(s.values)
        })
        .collect();
    let bounds = crate::tui::packs::shared::util::x_bounds(first.values);
    crate::tui::packs::shared::chart::legacy_chart(
        f,
        area,
        datasets,
        bounds,
        [0.0, 100.0],
        vec!["0%".into(), "50%".into(), "100%".into()],
        to_color(palette[ROLE_DIM]),
    );
}

/// The machine-wide average history: per tick the mean over every core
/// history that has that tick.
pub(crate) fn average_history(state: &dyn WidgetState) -> Vec<(f64, f64)> {
    let histories = state.cpu_history();
    let max_len = histories.iter().map(|h| h.len()).max().unwrap_or(0);
    let mut avg: Vec<(f64, f64)> = Vec::new();
    for tick in 0..max_len {
        let mut sum = 0.0;
        let mut n = 0;
        for core_hist in histories {
            if tick < core_hist.len() {
                sum += core_hist[tick].1;
                n += 1;
            }
        }
        if n > 0 {
            let x = histories[0].get(tick).map(|&(x, _)| x).unwrap_or(0.0);
            avg.push((x, sum / n as f64));
        }
    }
    avg
}
