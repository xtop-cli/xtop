//! Summary process-count row.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::processes::state_buckets;
use crate::tui::packs::shared::util::{
    truncate_chars, Painter, ROLE_ALERT, ROLE_DIM, ROLE_FG, ROLE_GOOD,
};
use ratatui::prelude::*;
use xtop_addon_api::model::ProcessInfo;

/// The process-count row: `Procs {total}` plus per-state counts when the
/// snapshot's process states are usable. Bucket labels are dim; the counts
/// take role colors (Run good, Sleep fg, Zombie alert, Idle/Stop/Other
/// dim). Single line, truncated — never wrapped.
pub(crate) fn procs_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    processes: &[ProcessInfo],
) -> u16 {
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);
    let good = to_color(palette[ROLE_GOOD]);
    let alert = to_color(palette[ROLE_ALERT]);

    let buckets = state_buckets(processes);
    let segments: Vec<(String, Style)> = {
        let mut segs: Vec<(String, Style)> = vec![(
            format!("Procs {}", processes.len()),
            Style::default().fg(fg_color).add_modifier(Modifier::BOLD),
        )];
        for (label, count) in &buckets {
            if *count == 0 {
                continue;
            }
            let role_color = match *label {
                "Run" => good,
                "Sleep" => fg_color,
                "Zombie" => alert,
                _ => dim,
            };
            // ` Run 2` — the count takes its own role color.
            segs.push((format!(" {label} "), Style::default().fg(dim)));
            segs.push((
                count.to_string(),
                Style::default().fg(role_color).add_modifier(Modifier::BOLD),
            ));
        }
        segs
    };
    let mut x = inner.x;
    for (text, style) in segments {
        let room = (inner.x + inner.width).saturating_sub(x);
        if room == 0 {
            break;
        }
        let text = truncate_chars(&text, room as usize);
        painter.text(x, y, &text, style);
        x += text.len() as u16;
    }
    y + 1
}
