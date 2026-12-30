//! Memory widget render entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{draw_frame, resolved_charset, ROLE_FG};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::memory::options::{selected_sections, SUMMARY_MAX_WIDTH};

use super::chart::draw_chart;
use super::details::draw_details;
use super::meters::draw_meters;
use super::summary::draw_summary;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());
    let Some(snap) = state.snapshot() else {
        return;
    };

    let mem_alert = snap.memory.percent > state.alerts().mem_high;
    let mut title = "Memory".to_string();
    if mem_alert {
        title = format!("Memory ⚠ {:.0}%", snap.memory.percent);
    }

    let inner = draw_frame(f, state, "memory", opts, title, fg, bg, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let (show_memory, show_available, show_swap) = selected_sections(opts);
    let charset = resolved_charset(state, "memory", opts);
    let palette = state.theme_palette();
    let fg_color = to_color(palette[ROLE_FG]);

    // Very narrow boxes collapse to one summary line with both meters.
    if inner.width < SUMMARY_MAX_WIDTH {
        draw_summary(
            f,
            snap,
            inner,
            show_memory,
            show_available,
            show_swap,
            fg_color,
        );
        return;
    }

    // The RAM free-share history (UX9.6): the kernel tracks the used
    // percent; the free share is derived honestly as `100 - used` per
    // sample and drives the RAM row's free braille spark.
    let free_hist: Option<Vec<f64>> = {
        let hist = state.mem_history();
        (hist.len() >= 2).then(|| {
            hist.iter()
                .map(|&(_, used)| (100.0 - used).clamp(0.0, 100.0))
                .collect()
        })
    };

    let y = draw_meters(
        f,
        state,
        snap,
        inner,
        palette,
        charset,
        show_memory,
        show_available,
        show_swap,
        free_hist.as_deref(),
    );
    let y = draw_details(f, snap, inner, y, palette);
    draw_chart(f, state, inner, y, palette, charset);
}
