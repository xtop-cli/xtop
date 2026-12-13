//! Disk I/O widget entry point and chart composition.

use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{
    draw_frame, resolved_charset, truncate_chars, Painter, ROLE_DIM, ROLE_FG, ROLE_RX, ROLE_TX,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::disk_io::chart::legacy_chart;
use crate::tui::packs::disk_io::rows::device_row;

/// At/above this inner width rows show the rate bars.
pub(crate) const BAR_WIDTH_MIN: u16 = 30;
/// Rate text uses space-less units below this width (`0B/s` vs `0 B/s`).
pub(crate) const COMPACT_MAX: u16 = 18;
/// The history chart needs at least this inner width.
const CHART_MIN_WIDTH: u16 = 16;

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

    let y = {
        let mut painter = Painter::new(f.buffer_mut());
        let mut y = inner.y;
        for d in snap.disk_io.iter().take(rows_cap as usize) {
            y = device_row(
                &mut painter,
                inner,
                y,
                d,
                max_read,
                max_write,
                rx,
                tx,
                dim,
                fg_color,
            );
        }
        // When the chart is running and the device list overflows its
        // reserved rows, a dim `+N more` hint replaces the tail (the chart
        // keeps the row budget below).
        if hist_on && (rows_cap as usize) < snap.disk_io.len() && y < inner.y + inner.height {
            painter.text(
                inner.x,
                y,
                &truncate_chars(
                    &format!("… +{} more", snap.disk_io.len() - rows_cap as usize),
                    inner.width as usize,
                ),
                Style::default().fg(dim),
            );
            y += 1;
        }
        y
    };

    if !hist_on {
        return;
    }

    // --- dual read/write history chart in the leftover rows ----------------
    let leftover = (inner.y + inner.height).saturating_sub(y);
    if leftover == 0 {
        return;
    }
    let charset = resolved_charset(state, "disk_io", opts);
    if leftover >= 3 && chart::engine_charset(charset) {
        let mut painter = Painter::new(f.buffer_mut());
        let style = Style::default().fg(dim);
        for x in inner.x..inner.x + inner.width {
            painter.put(x, y, '─', style);
        }
    }
    let plot_h = if leftover >= 3 && chart::engine_charset(charset) {
        leftover - 1
    } else {
        leftover
    };
    let plot = Rect::new(inner.x, y + leftover - plot_h, inner.width, plot_h);
    let y_max = rx_data
        .iter()
        .chain(tx_data.iter())
        .map(|&(_, v)| v)
        .fold(0.0_f64, f64::max)
        .max(1.0);
    let series = [
        chart::Series {
            values: &rx_data,
            role: Some(ROLE_RX),
        },
        chart::Series {
            values: &tx_data,
            role: Some(ROLE_TX),
        },
    ];
    let spec = chart::Spec {
        series: &series,
        y_max,
        alert_at: 100.0,
    };
    let engine_drew = {
        let mut painter = Painter::new(f.buffer_mut());
        chart::draw(&mut painter, palette, plot, charset, &spec)
    };
    if !engine_drew && plot_h >= 2 {
        legacy_chart(f, state, plot, &rx_data, &tx_data, y_max);
    }
}
