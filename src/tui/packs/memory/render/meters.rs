//! RAM/AVL/SWP meter row composition.

use crate::core::pack::glyph::ChartCharset;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{Painter, ROLE_ALERT};
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use crate::tui::packs::memory::meters::{meter_role, meter_row};
use crate::tui::packs::memory::options::avail_percent;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_meters(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    inner: Rect,
    palette: &[[u8; 3]; 16],
    charset: ChartCharset,
    show_memory: bool,
    show_available: bool,
    show_swap: bool,
    free_hist: Option<&[f64]>,
) -> u16 {
    let mut painter = Painter::new(f.buffer_mut());
    let mut y = inner.y;
    if show_memory {
        y = meter_row(
            &mut painter,
            inner,
            y,
            "RAM",
            snap.memory.used,
            snap.memory.total,
            snap.memory.percent,
            meter_role(snap.memory.percent, state.alerts().mem_high),
            palette,
            charset,
            Some(snap.memory.free),
            free_hist,
            state.alerts().mem_high,
        );
    }
    if show_available {
        if let Some(avail_pct) = avail_percent(&snap.memory) {
            // The available bar mirrors the used percentage inverted:
            // little headroom left reads alert, half or less warn, more
            // than half good (same gauge ramp, inverted input).
            let role = meter_role((100.0 - avail_pct).max(0.0), state.alerts().mem_high);
            y = meter_row(
                &mut painter,
                inner,
                y,
                "AVL",
                snap.memory.available,
                snap.memory.total,
                avail_pct,
                role,
                palette,
                charset,
                None,
                None,
                state.alerts().mem_high,
            );
        }
    }
    if show_swap {
        let pct = snap.swap.percent;
        let role = if pct > state.alerts().mem_high {
            ROLE_ALERT
        } else {
            meter_role(pct, state.alerts().mem_high)
        };
        y = meter_row(
            &mut painter,
            inner,
            y,
            "SWP",
            snap.swap.used,
            snap.swap.total,
            pct,
            role,
            palette,
            charset,
            Some(snap.swap.free),
            None,
            state.alerts().mem_high,
        );
    }
    y
}
