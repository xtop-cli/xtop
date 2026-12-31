//! Sensors widget render entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{
    draw_frame, resolved_charset, truncate_chars, Painter, ROLE_FG,
};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::CpuInfo;

use crate::tui::packs::sensors::rows::draw_fill;

use super::grid::draw_grid;
use super::layout::TEMP_CELL;
use super::title::frame_title;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());

    let title = frame_title(state);
    let inner = draw_frame(f, state, "sensors", opts, title, fg, bg, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    let Some(snap) = state.snapshot() else {
        return;
    };

    let palette = state.theme_palette();
    let cores = state.logical_core_count().max(1) as f64;
    let load_hist: Vec<(f64, f64)> = state.load_history().iter().copied().collect();
    let charset = resolved_charset(state, "sensors", opts);

    // The per-core temperature list: only cores that actually expose a
    // temperature (never fabricated).
    let warm: Vec<&CpuInfo> = snap.cpus.iter().filter(|c| c.temp_c.is_some()).collect();

    if warm.is_empty() {
        // Honest empty state: one line + the fill below (draw_fill draws
        // the load-average line once, then the history chart in the
        // leftover rows).
        let mut y = inner.y;
        {
            let mut painter = Painter::new(f.buffer_mut());
            painter.text(
                inner.x,
                y,
                &truncate_chars("no temperature data", inner.width as usize),
                Style::default().fg(to_color(palette[ROLE_FG])),
            );
            y += 1;
        }
        draw_fill(f, state, inner, y, charset, &load_hist, cores);
        return;
    }

    // Temperature grid: column-major; cells `CPU{n} NN°` with the value
    // colored by the ramp. Columns only when every column keeps its width.
    let label_w = warm
        .iter()
        .map(|c| format!("CPU{}", c.cpu_id).len() as u16)
        .max()
        .unwrap_or(4);
    let cell_w = (label_w + 1 + TEMP_CELL).max(inner.width.min(9));
    let cols = if inner.width >= cell_w * 2 {
        ((inner.width / cell_w) as usize).min(warm.len())
    } else {
        1
    }
    .max(1);
    let per_col = warm.len().div_ceil(cols);
    let rows_used = per_col.min(inner.height as usize);
    let single_col = cols == 1;

    draw_grid(
        f, inner, palette, &warm, rows_used, cols, cell_w, single_col,
    );

    let grid_rows = rows_used as u16;
    let y = inner.y + grid_rows;

    if warm.len() > rows_used * cols {
        // Clipped rows: the grid owns every drawn row; nothing else fits.
        return;
    }
    draw_fill(f, state, inner, y, charset, &load_hist, cores);
}
