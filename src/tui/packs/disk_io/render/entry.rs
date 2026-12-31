//! Disk I/O widget entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{draw_frame, Painter, ROLE_DIM, ROLE_FG, ROLE_RX, ROLE_TX};
use ratatui::prelude::*;
use ratatui::Frame;

use super::devices::draw_devices;
use super::history::draw_history;
use super::layout::CHART_MIN_WIDTH;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());

    let inner = draw_frame(f, state, "disk_io", opts, "Disk I/O", fg, bg, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let Some(snap) = state.snapshot() else {
        return;
    };
    if snap.disk_io.is_empty() {
        let mut painter = Painter::new(f.buffer_mut());
        painter.text(
            inner.x,
            inner.y,
            "No disk I/O data",
            Style::default().fg(fg),
        );
        return;
    }

    let palette = state.theme_palette();
    let rx = to_color(palette[ROLE_RX]);
    let tx = to_color(palette[ROLE_TX]);
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);
    let max_read = snap
        .disk_io
        .iter()
        .map(|d| d.read_speed)
        .fold(0.0_f64, f64::max)
        .max(1.0);
    let max_write = snap
        .disk_io
        .iter()
        .map(|d| d.write_speed)
        .fold(0.0_f64, f64::max)
        .max(1.0);

    // The dual history chart can run when the box is wide enough and both
    // aggregate histories carry at least two samples; it then reserves the
    // rows below the device list (rows keep at least two text rows).
    let rx_data: Vec<(f64, f64)> = state.disk_read_history().iter().copied().collect();
    let tx_data: Vec<(f64, f64)> = state.disk_write_history().iter().copied().collect();
    let hist_on = inner.width >= CHART_MIN_WIDTH && rx_data.len() >= 2 && tx_data.len() >= 2;

    let rows_cap = if hist_on {
        inner
            .height
            .saturating_sub(2)
            .min(snap.disk_io.len() as u16)
    } else {
        inner.height.min(snap.disk_io.len() as u16)
    };

    let y = draw_devices(
        f,
        &snap.disk_io,
        inner,
        rows_cap,
        hist_on,
        max_read,
        max_write,
        rx,
        tx,
        dim,
        fg_color,
    );
    if !hist_on {
        return;
    }
    draw_history(f, state, inner, y, opts, palette, dim, &rx_data, &tx_data);
}
