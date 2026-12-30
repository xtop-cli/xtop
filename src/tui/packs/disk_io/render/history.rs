//! Dual read/write history chart in the leftover rows.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{resolved_charset, Painter, ROLE_RX, ROLE_TX};
use ratatui::prelude::*;
use ratatui::Frame;
use serde_json::Value;

use crate::tui::packs::disk_io::chart::legacy_chart;

/// Draw the leftover-row read/write chart when the box allows it.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_history(
    f: &mut Frame,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    opts: Option<&Value>,
    palette: &[[u8; 3]; 16],
    dim: Color,
    rx_data: &[(f64, f64)],
    tx_data: &[(f64, f64)],
) {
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
            values: rx_data,
            role: Some(ROLE_RX),
        },
        chart::Series {
            values: tx_data,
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
        legacy_chart(f, state, plot, rx_data, tx_data, y_max);
    }
}
