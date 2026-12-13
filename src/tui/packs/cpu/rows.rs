//! The per-core grid rows (labels, percent, frequency, heat mark, bar,
//! temperature).

use crate::core::plugin_contract::model::CpuInfo;
use crate::core::render::glyph::{to_color, ChartCharset};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart::{spark_glyph, spark_levels};
use crate::tui::packs::shared::util::{
    block_bar, gauge_gradient, temp_color, Painter, ROLE_ALERT, ROLE_DIM, ROLE_FG, TEMP_HOT_C,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::cpu::options::{BAR_MIN_WIDTH, FREQ_WIDTH, PCT_WIDTH, TEMP_WIDTH};

/// Which extras survive in a column of `col_w` (temperature drops before
/// frequency; the bar keeps at least [`BAR_MIN_WIDTH`] cells).
pub(crate) fn fit_extras(
    col_w: u16,
    prefix_w: u16,
    want_freq: bool,
    want_temp: bool,
) -> (bool, bool) {
    let mut freq = want_freq;
    let mut temp = want_temp;
    loop {
        let bar_w = col_w as i32
            - prefix_w as i32
            - if freq { 1 + FREQ_WIDTH as i32 } else { 0 }
            - if temp { 2 + TEMP_WIDTH as i32 } else { 0 };
        if bar_w >= BAR_MIN_WIDTH as i32 {
            return (freq, temp);
        }
        if temp {
            temp = false;
        } else if freq {
            freq = false;
        } else {
            return (false, false);
        }
    }
}

/// Paint the per-core grid. `rows_per_col` rows in `cols` columns, each
/// `col_w` wide with a one-cell `gutter` between columns. Never paints
/// outside `inner`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_grid(
    f: &mut Frame,
    state: &dyn WidgetState,
    shown: &[&CpuInfo],
    inner: Rect,
    rows_per_col: usize,
    cols: u16,
    col_w: u16,
    gutter: u16,
    label_w: u16,
    prefix_w: u16,
    use_freq: bool,
    use_temp: bool,
    charset: ChartCharset,
) {
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);
    let mut painter = Painter::new(f.buffer_mut());
    let shown_rows = (rows_per_col * cols as usize).min(shown.len());
    for (i, &cpu) in shown.iter().enumerate().take(shown_rows) {
        let col = i / rows_per_col;
        let row = i % rows_per_col;
        let x0 = inner.x + (col as u16) * (col_w + gutter);
        let y = inner.y + row as u16;
        let usage = cpu.usage;
        let role = if usage > state.alerts().cpu_high {
            ROLE_ALERT
        } else {
            gauge_gradient(usage, state.alerts().cpu_high)
        };
        let color = to_color(palette[role]);
        // Label (fixed width, left).
        painter.text(
            x0,
            y,
            &format!(
                "{:<label_w$}",
                format!("CPU{}", cpu.cpu_id),
                label_w = label_w as usize
            ),
            Style::default().fg(fg_color),
        );
        // Percent cell (right-aligned in PCT_WIDTH, role colored).
        let pct = format!("{:.0}%", usage);
        let x_pct = x0 + label_w + 1 + PCT_WIDTH.saturating_sub(pct.len() as u16);
        painter.text(
            x_pct,
            y,
            &pct,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        );
        // Frequency cell (right-aligned, dim) when enabled.
        let mut x_bar = x0 + prefix_w;
        if use_freq {
            if cpu.frequency > 0 {
                let freq = format!("{:.2}GHz", cpu.frequency as f64 / 1000.0);
                let x_freq = x0 + prefix_w + 1 + FREQ_WIDTH.saturating_sub(freq.len() as u16);
                painter.text(x_freq, y, &freq, Style::default().fg(dim));
            }
            x_bar += FREQ_WIDTH + 1;
        }
        // Gradient bar filling the remainder of this column only — a
        // two-column grid must never let a bar run into the neighboring
        // column; the braille heat mark + temperature cell sit right of
        // the bar when on.
        let col_end = x0 + col_w;
        let temp_reserved = if use_temp { 2 + TEMP_WIDTH } else { 0 };
        let bar_end = col_end.saturating_sub(temp_reserved);
        let bar_w = bar_end.saturating_sub(x_bar);
        block_bar(
            &mut painter,
            x_bar,
            y,
            bar_w,
            usage,
            Style::default().fg(color),
        );
        // Per-core heat mark (UX9.5): one braille cell whose height is
        // the temperature's share of the hot anchor, colored by the
        // heat ramp — the braille/block glyph follows the resolved
        // charset. Never fabricated: only when this core reports a
        // temperature.
        if use_temp {
            if let Some(t) = cpu.temp_c {
                let pct = (t / TEMP_HOT_C * 100.0).clamp(0.0, 100.0);
                let levels = spark_levels(charset);
                let level = ((pct as f64) / 100.0 * levels as f64).round() as usize;
                let glyph = spark_glyph(charset, level.max(1));
                painter.put(
                    col_end - TEMP_WIDTH - 1,
                    y,
                    glyph,
                    Style::default().fg(temp_color(palette, t)),
                );
            }
        }
        // Temperature cell (right-aligned in TEMP_WIDTH, ramp colored).
        if use_temp {
            if let Some(t) = cpu.temp_c {
                let temp = format!("{t:.0}°");
                let x_temp = col_end - TEMP_WIDTH;
                painter.text(
                    x_temp + TEMP_WIDTH.saturating_sub(temp.len() as u16),
                    y,
                    &temp,
                    Style::default()
                        .fg(temp_color(palette, t))
                        .add_modifier(Modifier::BOLD),
                );
            }
        }
    }
}
