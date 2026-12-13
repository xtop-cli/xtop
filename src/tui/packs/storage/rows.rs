//! The tall per-disk meter blocks.

use crate::core::plugin_contract::model::DiskInfo;
use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::util::{
    block_bar, format_used_free, truncate_chars, Painter, ROLE_ALERT, ROLE_GOOD, ROLE_WARN,
};
use ratatui::prelude::*;

use crate::tui::packs::storage::render::PCT_WIDTH;

/// One disk meter block inside `rows_h` (>= 2) rows starting at `y`: mount
/// line (label + right-aligned `NN% used/total` when it fits), then the
/// `U` used bar (with a second row), then the `A` available bar (with a
/// third row). Bars span their whole line — per-disk bars scale with the
/// box height.
#[allow(clippy::too_many_arguments)]
pub(crate) fn disk_block(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    rows_h: u16,
    disk: &DiskInfo,
    fg_color: Color,
    dim: Color,
) {
    let pct = disk.percent;
    let role = if pct >= state.alerts().disk_high {
        ROLE_ALERT
    } else if pct >= 50.0 {
        ROLE_WARN
    } else {
        ROLE_GOOD
    };
    let palette = state.theme_palette();
    let color = to_color(palette[role]);
    let avail_pct = if disk.total_space == 0 {
        0.0
    } else {
        disk.available_space as f64 / disk.total_space as f64 * 100.0
    };
    // Avail mirrors the used ramp inverted (used past the threshold reads
    // alert: little headroom left).
    let avail_role = if 100.0 - avail_pct >= state.alerts().disk_high {
        ROLE_ALERT
    } else if avail_pct <= 50.0 {
        ROLE_WARN
    } else {
        ROLE_GOOD
    };
    let avail_color = to_color(palette[avail_role]);

    // Line 1: mount | (right) NN% used/total when the width allows.
    let label_w = 12u16.min(inner.width.saturating_sub(1));
    let details = state.snapshot().and_then(|snapshot| {
        snapshot
            .details
            .disks
            .iter()
            .find(|details| details.mount_point == disk.mount_point)
    });
    let label = match details {
        Some(details) => format!("{} {}", disk.mount_point, details.kind),
        None => disk.mount_point.clone(),
    };
    painter.text(
        inner.x,
        y,
        &truncate_chars(&label, label_w as usize),
        Style::default().fg(fg_color).add_modifier(Modifier::BOLD),
    );
    if inner.width >= 36 {
        let free = disk.total_space.saturating_sub(disk.used_space);
        let amounts = if disk.total_space > 0 {
            format_used_free(disk.used_space, free)
        } else {
            String::new()
        };
        let inodes = details
            .and_then(|details| details.inodes_percent)
            .map(|percent| format!("  ino {percent:.0}%"))
            .unwrap_or_default();
        let detail = format!("{pct:.0}%  {amounts}{inodes}");
        let detail_w = detail.len() as u16;
        painter.text(
            inner.x + inner.width - detail_w,
            y,
            &detail,
            Style::default().fg(dim),
        );
    } else if inner.width >= 20 {
        let pct_text = format!("{:.0}%", pct);
        painter.text(
            inner.x + inner.width - PCT_WIDTH,
            y,
            &pct_text,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        );
    }

    // Bars: `U` (used) when the block has >= 2 rows, `A` (available) with
    // a third row. Spare rows repeat nothing (no capacity history exists);
    // the block simply ends.
    if rows_h >= 2 {
        let bar_w = inner.width.saturating_sub(2);
        painter.text(inner.x, y + 1, "U", Style::default().fg(dim));
        painter.text(inner.x + 1, y + 1, " ", Style::default().fg(dim));
        block_bar(
            painter,
            inner.x + 2,
            y + 1,
            bar_w,
            pct,
            Style::default().fg(color),
        );
    }
    if rows_h >= 3 {
        let bar_w = inner.width.saturating_sub(2);
        painter.text(inner.x, y + 2, "A", Style::default().fg(dim));
        painter.text(inner.x + 1, y + 2, " ", Style::default().fg(dim));
        block_bar(
            painter,
            inner.x + 2,
            y + 2,
            bar_w,
            avail_pct,
            Style::default().fg(avail_color),
        );
    }
}
