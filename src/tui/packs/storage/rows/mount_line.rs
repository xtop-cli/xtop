//! Disk block mount line and detail text.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{format_used_free, truncate_chars, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::DiskInfo;

use crate::tui::packs::storage::render::PCT_WIDTH;

/// Line 1: mount | (right) NN% used/total when the width allows.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_mount_line(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    y: u16,
    disk: &DiskInfo,
    pct: f64,
    color: Color,
    dim: Color,
    fg_color: Color,
) {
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
}
