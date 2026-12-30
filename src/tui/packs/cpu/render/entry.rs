//! CPU widget render entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::options::{boolean, core_selection, CpuChart};
use crate::tui::packs::shared::util::{draw_frame, resolved_charset, truncate_chars};
use ratatui::prelude::*;
use ratatui::Frame;
use serde_json::Value;

use crate::tui::packs::cpu::options::{TempPref, MODEL_MAX_CHARS};

use super::body::render_body;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());
    let Some(snap) = state.snapshot() else {
        return;
    };

    // UX9.5 title: the CPU model name (sanitized/truncated) when the
    // kernel reports one, plus the existing max-temperature suffix.
    let model = state.sys_info().cpu_model;
    let mut title = String::from("CPU");
    if let Some(model) = &model {
        let shown = truncate_chars(model, MODEL_MAX_CHARS);
        title.push_str(&format!(" ({shown})"));
    }
    if snap.cpu_temp > 0.0 {
        if model.is_some() {
            title.push_str(&format!(" — Max {:.0}°C", snap.cpu_temp));
        } else {
            title.push_str(&format!(" (Max: {:.1}°C)", snap.cpu_temp));
        }
    }
    // Long model names must never spill over the frame: the title is cut
    // to the area width with a visible `…` when needed.
    let title = truncate_chars(&title, area.width.saturating_sub(4).max(8) as usize);

    let inner = draw_frame(f, state, "cpu", opts, title, fg, bg, area);
    if snap.cpus.is_empty() || inner.height == 0 || inner.width == 0 {
        return;
    }

    let selection = match opts {
        None => core_selection(&Value::Null, "cores"),
        Some(o) => core_selection(o, "cores"),
    };
    let shown = selection.resolve(&snap.cpus);
    if shown.is_empty() {
        return;
    }
    let show_freq = opts.and_then(|o| boolean(o, "show_freq")).unwrap_or(false);
    let temp_pref = TempPref::from_options(opts);
    let chart_mode = CpuChart::from_options(opts, "chart");
    let charset = resolved_charset(state, "cpu", opts);

    render_body(
        f, state, &shown, inner, show_freq, temp_pref, chart_mode, charset,
    );
}
