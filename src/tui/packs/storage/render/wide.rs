//! Wide storage rows with detail and free-share spark.

use crate::core::pack::glyph::ChartCharset;
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{block_bar, format_used_free, truncate_chars, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::DiskInfo;

use super::free_share::{draw_spark, free_role};
use super::layout::{FREE_SPARK_W, SPARK_MIN_WIDTH};

/// [mount][bar........][NN%  used X · free Y][free-share spark]
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_wide_row(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    x: u16,
    y: u16,
    disk: &DiskInfo,
    pct: f64,
    color: Color,
    fg_color: Color,
    palette: &[[u8; 3]; 16],
    charset: ChartCharset,
) {
    // UX9.6: the wide rows show the used AND free amounts (free =
    // total − used, honest — the kernel maps `used_space` exactly
    // this way); the free amount and the trailing braille spark of
    // the free share are colored by the used ramp (a nearly full
    // disk paints alert, plenty of free space the good role). The
    // spark only when the row keeps a 4-cell bar after it. sinf
    // extended details add the disk kind and inode usage.
    let label_w = 12u16.min(inner.width);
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
    let free = disk.total_space.saturating_sub(disk.used_space);
    let used_free = if disk.total_space > 0 {
        format_used_free(disk.used_space, free)
    } else {
        String::new()
    };
    let inodes = details
        .and_then(|details| details.inodes_percent)
        .map(|percent| format!("  ino {percent:.0}%"))
        .unwrap_or_default();
    let detail = format!("{pct:.0}%  {used_free}{inodes}");
    let detail_w = detail.len() as u16;
    let spark_w = if inner.width >= SPARK_MIN_WIDTH
        && inner.width >= label_w + 1 + 4 + 1 + detail_w + 1 + FREE_SPARK_W
    {
        FREE_SPARK_W
    } else {
        0
    };
    let bar_w = inner
        .width
        .saturating_sub(label_w + 1 + detail_w + 1 + spark_w + if spark_w > 0 { 1 } else { 0 });
    painter.text(
        x,
        y,
        &truncate_chars(&label, label_w as usize),
        Style::default().fg(fg_color),
    );
    if bar_w >= 4 {
        block_bar(
            painter,
            x + label_w + 1,
            y,
            bar_w,
            pct,
            Style::default().fg(color),
        );
    }
    let detail_x = x + inner.width - detail_w - spark_w - if spark_w > 0 { 1 } else { 0 };
    let free_role = free_role(state, disk, free);
    painter.text(
        detail_x,
        y,
        &detail,
        Style::default().fg(crate::core::pack::glyph::to_color(palette[free_role])),
    );
    if spark_w > 0 && disk.total_space > 0 {
        draw_spark(
            painter, palette, disk, charset, free, free_role, x, inner, y, spark_w,
        );
    }
}
