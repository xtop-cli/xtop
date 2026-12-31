//! Storage widget render entry point.

use crate::core::pack::glyph::to_color;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{
    draw_frame, resolved_charset, Painter, ROLE_ALERT, ROLE_DIM, ROLE_FG, ROLE_GOOD, ROLE_WARN,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::storage::rows::disk_block;
use crate::tui::packs::storage::selection::resolve_selection;

use super::compact::draw_compact_row;
use super::layout::{FULL_WIDTH, TALL_MIN_WIDTH};
use super::wide::draw_wide_row;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());

    let inner = draw_frame(f, state, "storage", opts, "Storage", fg, bg, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let Some(snap) = state.snapshot() else {
        return;
    };
    if snap.disks.is_empty() {
        return;
    }
    let selected = resolve_selection(&snap.disks, opts);
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);
    let fg_color = to_color(palette[ROLE_FG]);

    // Block mode: when the box gives each mount at least two rows, every
    // mount renders as a meter block — mount line, then the `U` used bar
    // (plus the `A` available bar with a third row) — so the per-disk bars
    // scale with the box height. Otherwise each mount keeps one row; rows
    // never wrap and never leave an interior gap.
    let n = selected.len() as u16;
    let per_disk = inner.height.checked_div(n).unwrap_or(0);
    let blocks = per_disk >= 2 && inner.height >= 4 && inner.width >= TALL_MIN_WIDTH;
    if blocks {
        let mut painter = Painter::new(f.buffer_mut());
        for (i, disk) in selected.iter().enumerate() {
            let y = inner.y + i as u16 * per_disk;
            disk_block(&mut painter, state, inner, y, per_disk, disk, fg_color, dim);
        }
        return;
    }

    let charset = resolved_charset(state, "storage", opts);
    let mut painter = Painter::new(f.buffer_mut());
    let rows = inner.height.min(selected.len() as u16);
    for (i, disk) in selected.iter().enumerate().take(rows as usize) {
        let pct = disk.percent;
        let role = if pct >= state.alerts().disk_high {
            ROLE_ALERT
        } else if pct >= 50.0 {
            ROLE_WARN
        } else {
            ROLE_GOOD
        };
        let color = to_color(palette[role]);
        let y = inner.y + i as u16;
        let x = inner.x;

        if inner.width >= FULL_WIDTH {
            draw_wide_row(
                &mut painter,
                state,
                inner,
                x,
                y,
                disk,
                pct,
                color,
                fg_color,
                palette,
                charset,
            );
        } else {
            draw_compact_row(&mut painter, inner, x, y, disk, pct, color, fg_color);
        }
    }
}
