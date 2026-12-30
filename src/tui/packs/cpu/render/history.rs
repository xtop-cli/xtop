//! Leftover-row history chart and compact numeric fallback.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{format_watts, Painter, ROLE_DIM};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::cpu::chart::{draw_history_area, unified_bar_row};

use super::plot::{machine_avg, Plot};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_leftover(
    f: &mut Frame,
    state: &dyn WidgetState,
    inner: Rect,
    grid_rows: usize,
    leftover: u16,
    wide_enough: bool,
    shown_len: usize,
    plot: Option<&Plot>,
    max_temp: Option<f32>,
    charset: ChartCharset,
) {
    // The first leftover row (when at least two remain) is the unified
    // usage+temp+power bar; the rows below it host the history chart (or a
    // compact numeric summary when no chartable history exists).
    if let Some(plot) = plot {
        if wide_enough {
            let series = plot.series();
            if leftover >= 2 {
                // Unified usage+temp+power row above the history plot.
                let mut painter = Painter::new(f.buffer_mut());
                let unify_y = inner.y + grid_rows as u16;
                unified_bar_row(
                    &mut painter,
                    state,
                    inner,
                    unify_y,
                    machine_avg(state),
                    max_temp,
                    state.sys_info().package_power_w,
                );
                draw_history_area(
                    f,
                    state,
                    inner,
                    leftover - 1,
                    charset,
                    &series,
                    state.alerts().cpu_high,
                );
                return;
            }
            // A single leftover row: the classic one-row history (sparkline)
            // keeps the row — the unify row needs two.
            draw_history_area(
                f,
                state,
                inner,
                leftover,
                charset,
                &series,
                state.alerts().cpu_high,
            );
            return;
        }
    }

    // No chartable history (or the area is too narrow): compact numeric
    // summary instead of garbage. A package-power readout trails the line
    // when the kernel reports one (UX9.5 "power line" fallback).
    let avg = machine_avg(state);
    let total = state.snapshot().map(|s| s.cpus.len()).unwrap_or(0);
    let mut line = if shown_len != total {
        format!("Cores: {}/{}  Avg: {:.0}%", shown_len, total, avg)
    } else {
        format!("Avg: {:.0}%", avg)
    };
    if let Some(w) = state.sys_info().package_power_w {
        line.push_str(&format!("  Pkg {}W", format_watts(w)));
    }
    let mut painter = Painter::new(f.buffer_mut());
    painter.text(
        inner.x,
        inner.y + grid_rows as u16,
        &line,
        Style::default().fg(to_color(state.theme_palette()[ROLE_DIM])),
    );
}
