//! Per-core grid painting.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{
    block_bar, gauge_gradient, Painter, ROLE_ALERT, ROLE_DIM, ROLE_FG,
};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::CpuInfo;

use crate::tui::packs::cpu::options::{PCT_WIDTH, TEMP_WIDTH};

use super::extras::{paint_freq, paint_temp};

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
        let mut x_bar = x0 + prefix_w;
        if use_freq {
            paint_freq(&mut painter, cpu, x0, prefix_w, y, dim);
            x_bar += crate::tui::packs::cpu::options::FREQ_WIDTH + 1;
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
        if use_temp {
            paint_temp(&mut painter, palette, cpu, charset, col_end, y);
        }
    }
}
