//! Sensors widget entry point and temperature grid.

use crate::core::plugin_contract::model::CpuInfo;
use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::util::{
    block_bar, draw_frame, resolved_charset, temp_color, truncate_chars, Painter, ROLE_FG,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::sensors::rows::draw_fill;

/// The load chart needs at least this inner width.
pub(crate) const CHART_MIN_WIDTH: u16 = 12;
/// Bar fill endpoint: a core at/over this temperature shows a full bar.
const BAR_HOT_C: f32 = 80.0;
/// Temperature cell width (right-aligned `100°`).
const TEMP_CELL: u16 = 4;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());

    // Title max: `snapshot().cpu_temp` when the kernel reports one,
    // otherwise the maximum per-core `temp_c` (never fabricated).
    let snap_for_title = state.snapshot();
    let global_max = snap_for_title.map(|s| s.cpu_temp).unwrap_or(0.0);
    let core_max = snap_for_title
        .map(|s| {
            s.cpus
                .iter()
                .filter_map(|c| c.temp_c)
                .fold(0.0_f32, f32::max)
        })
        .unwrap_or(0.0);
    let max = if global_max > 0.0 {
        global_max
    } else {
        core_max as f64
    };
    let title = if max > 0.0 {
        format!("Sensors (Max: {max:.1}°C)")
    } else {
        "Sensors".to_string()
    };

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

    {
        let mut painter = Painter::new(f.buffer_mut());
        for (i, core) in warm
            .iter()
            .enumerate()
            .take((rows_used * cols).min(warm.len()))
        {
            let col = i / rows_used;
            let row = i % rows_used;
            let x0 = inner.x + col as u16 * cell_w;
            let ry = inner.y + row as u16;
            let t = core.temp_c.unwrap_or(0.0);
            let ramp = temp_color(palette, t);
            let label = format!("CPU{}", core.cpu_id);
            // The cell clips to its own column (or the box, single column).
            let room = if single_col {
                (inner.x + inner.width).saturating_sub(x0)
            } else {
                cell_w
            };
            let value = format!("{t:.0}°");
            if single_col {
                // `CPU0 47°` plus a ramp bar filling the row when wide
                // enough.
                let label_room = (inner.x + inner.width).saturating_sub(x0);
                let label = truncate_chars(&label, label_room as usize);
                painter.text(
                    x0,
                    ry,
                    &label,
                    Style::default().fg(to_color(palette[ROLE_FG])),
                );
                let mut used = label.len() as u16;
                let room_after = (inner.x + inner.width).saturating_sub(x0 + used);
                if room_after > 0 {
                    // The value is right-aligned in its slot and degrades
                    // by truncation (never past the frame).
                    let value_room = room_after.min(TEMP_CELL);
                    let value = if value.len() as u16 > room_after {
                        truncate_chars(&value, room_after as usize)
                    } else {
                        value
                    };
                    let x_value = x0 + used + value_room.saturating_sub(value.len() as u16);
                    painter.text(
                        x_value,
                        ry,
                        &value,
                        Style::default().fg(ramp).add_modifier(Modifier::BOLD),
                    );
                    used += value_room + 1;
                }
                let bar_w = (inner.x + inner.width).saturating_sub(x0 + used);
                if bar_w >= 3 {
                    block_bar(
                        &mut painter,
                        x0 + used,
                        ry,
                        bar_w,
                        (t / BAR_HOT_C * 100.0) as f64,
                        Style::default().fg(ramp),
                    );
                }
            } else {
                let label = truncate_chars(&label, room as usize);
                painter.text(
                    x0,
                    ry,
                    &label,
                    Style::default().fg(to_color(palette[ROLE_FG])),
                );
                let x_temp = x0 + label.len() as u16 + 1;
                painter.text(
                    x_temp,
                    ry,
                    &value,
                    Style::default().fg(ramp).add_modifier(Modifier::BOLD),
                );
            }
        }
    }

    let grid_rows = rows_used as u16;
    let y = inner.y + grid_rows;

    if warm.len() > rows_used * cols {
        // Clipped rows: the grid owns every drawn row; nothing else fits.
        return;
    }
    draw_fill(f, state, inner, y, charset, &load_hist, cores);
}
