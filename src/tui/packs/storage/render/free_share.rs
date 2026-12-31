//! Free-share headroom role and braille bar.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{Painter, ROLE_ALERT, ROLE_GOOD, ROLE_WARN};
use ratatui::prelude::*;
use xtop_addon_api::model::DiskInfo;

pub(super) fn free_role(state: &dyn WidgetState, disk: &DiskInfo, free: u64) -> usize {
    if disk.total_space > 0 {
        let used_share = (100.0 - (free as f64 / disk.total_space as f64 * 100.0)).max(0.0);
        if used_share >= state.alerts().disk_high {
            ROLE_ALERT
        } else if used_share >= 50.0 {
            ROLE_WARN
        } else {
            ROLE_GOOD
        }
    } else {
        ROLE_GOOD
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_spark(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    disk: &DiskInfo,
    charset: ChartCharset,
    free: u64,
    free_role: usize,
    x: u16,
    inner: Rect,
    y: u16,
    spark_w: u16,
) {
    // Free-share braille bar (UX9.6). DiskInfo has no capacity
    // history, so there is no free *series* to spark — the
    // cells show the current free share as one honest braille
    // bar (height = free share of the disk, color = headroom
    // ramp), the same visual language as the cpu temp marks.
    let free_share = free as f64 / disk.total_space as f64 * 100.0;
    let levels = chart::spark_levels(charset);
    let level = (free_share / 100.0 * levels as f64).round() as usize;
    if level > 0 {
        let glyph = chart::spark_glyph(charset, level);
        let spark_x = x + inner.width - spark_w;
        for k in 0..spark_w {
            painter.put(
                spark_x + k,
                y,
                glyph,
                Style::default().fg(to_color(palette[free_role])),
            );
        }
    }
}
