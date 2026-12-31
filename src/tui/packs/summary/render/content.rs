//! The five summary content rows.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{format_used_over_total, Painter};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use crate::tui::packs::summary::rows::{cpu_avg, gauge_row, load_row, procs_row, uptime_row};

pub(super) fn draw_content_rows(
    f: &mut Frame,
    state: &dyn WidgetState,
    inner: Rect,
    content_rows: u16,
    snap: &SystemSnapshot,
    cores: f64,
) {
    let mut painter = Painter::new(f.buffer_mut());
    let mut y = inner.y;
    for row in 0..content_rows {
        y = match row {
            0 => load_row(
                &mut painter,
                state,
                inner,
                y,
                snap.load_avg.one,
                snap.load_avg.five,
                snap.load_avg.fifteen,
                cores,
            ),
            1 => gauge_row(
                &mut painter,
                state,
                inner,
                y,
                "CPU",
                cpu_avg(snap),
                None,
                state.alerts().cpu_high,
                Some(&format!("{cores:.0}c")),
            ),
            2 => {
                let detail = (snap.memory.total > 0)
                    .then(|| format_used_over_total(snap.memory.used, snap.memory.total));
                gauge_row(
                    &mut painter,
                    state,
                    inner,
                    y,
                    "Mem",
                    snap.memory.percent,
                    detail.as_deref(),
                    state.alerts().mem_high,
                    None,
                )
            }
            3 => procs_row(&mut painter, state, inner, y, &snap.processes),
            _ => uptime_row(&mut painter, state, inner, y, snap.uptime),
        };
    }
}
