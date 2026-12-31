//! Per-device row list and overflow hint.

use crate::tui::packs::shared::util::{truncate_chars, Painter};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::DiskIOInfo;

use crate::tui::packs::disk_io::rows::device_row;

/// Draw the visible device rows and the `+N more` hint when the list
/// overflows its reserved rows; returns the y below the last drawn line.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_devices(
    f: &mut Frame,
    disks: &[DiskIOInfo],
    inner: Rect,
    rows_cap: u16,
    hist_on: bool,
    max_read: f64,
    max_write: f64,
    rx: Color,
    tx: Color,
    dim: Color,
    fg_color: Color,
) -> u16 {
    let mut painter = Painter::new(f.buffer_mut());
    let mut y = inner.y;
    for d in disks.iter().take(rows_cap as usize) {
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
    if hist_on && (rows_cap as usize) < disks.len() && y < inner.y + inner.height {
        painter.text(
            inner.x,
            y,
            &truncate_chars(
                &format!("… +{} more", disks.len() - rows_cap as usize),
                inner.width as usize,
            ),
            Style::default().fg(dim),
        );
        y += 1;
    }
    y
}
