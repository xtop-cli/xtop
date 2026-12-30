//! Temperature grid composition.

use crate::tui::packs::shared::util::{temp_color, Painter};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::CpuInfo;

use super::cells::{draw_grid_cell, draw_single_cell};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_grid(
    f: &mut Frame,
    inner: Rect,
    palette: &[[u8; 3]; 16],
    warm: &[&CpuInfo],
    rows_used: usize,
    cols: usize,
    cell_w: u16,
    single_col: bool,
) {
    let mut painter = Painter::new(f.buffer_mut());
    for (i, core) in warm
        .iter()
        .enumerate()
        .take((rows_used * cols).min(warm.len()))
    {
        let col = i / rows_used;
        let row = i % rows_used;
        let cell_x = inner.x + col as u16 * cell_w;
        let ry = inner.y + row as u16;
        let t = core.temp_c.unwrap_or(0.0);
        let ramp = temp_color(palette, t);
        let label = format!("CPU{}", core.cpu_id);
        // The cell clips to its own column (or the box, single column).
        let room = if single_col {
            (inner.x + inner.width).saturating_sub(cell_x)
        } else {
            cell_w
        };
        let value = format!("{t:.0}°");
        if single_col {
            draw_single_cell(
                &mut painter,
                palette,
                inner,
                cell_x,
                ry,
                &label,
                &value,
                t,
                ramp,
            );
        } else {
            draw_grid_cell(
                &mut painter,
                palette,
                cell_x,
                ry,
                &label,
                &value,
                room,
                ramp,
            );
        }
    }
}
