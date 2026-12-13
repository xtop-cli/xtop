//! Storage widget entry point and row composition.

use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::{
    block_bar, draw_frame, format_used_free, resolved_charset, truncate_chars, Painter, ROLE_ALERT,
    ROLE_DIM, ROLE_FG, ROLE_GOOD, ROLE_WARN,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::storage::rows::disk_block;
use crate::tui::packs::storage::selection::resolve_selection;

/// At/above this inner width rows append the `used/total` detail text.
const FULL_WIDTH: u16 = 36;
/// Below this inner width rows become `mount NN%` text only.
const TEXT_ONLY_MAX: u16 = 11;
/// Percent cell width (right-aligned `100%`).
pub(crate) const PCT_WIDTH: u16 = 4;
/// Tall mode needs at least this width (labels + bars of the meter blocks).
const TALL_MIN_WIDTH: u16 = 18;
/// Width of the per-row free-share braille spark (UX9.6).
const FREE_SPARK_W: u16 = 6;
/// The free-share spark needs at least this inner width to appear (rows
/// stay dense; narrower rows keep the bar/detail tiers).
const SPARK_MIN_WIDTH: u16 = 60;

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
            // [mount][bar........][NN%  used X · free Y][free-share spark]
            //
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
            let bar_w = inner.width.saturating_sub(
                label_w + 1 + detail_w + 1 + spark_w + if spark_w > 0 { 1 } else { 0 },
            );
            painter.text(
                x,
                y,
                &truncate_chars(&label, label_w as usize),
                Style::default().fg(fg_color),
            );
            if bar_w >= 4 {
                block_bar(
                    &mut painter,
                    x + label_w + 1,
                    y,
                    bar_w,
                    pct,
                    Style::default().fg(color),
                );
            }
            let detail_x = x + inner.width - detail_w - spark_w - if spark_w > 0 { 1 } else { 0 };
            let free_role = if disk.total_space > 0 {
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
            };
            painter.text(
                detail_x,
                y,
                &detail,
                Style::default().fg(to_color(palette[free_role])),
            );
            if spark_w > 0 && disk.total_space > 0 {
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
            continue;
        }

        if inner.width >= TEXT_ONLY_MAX {
            // [mount…][NN%][bar] — the label yields space to the bar.
            let bar_min = 4u16;
            let label_w = inner.width.saturating_sub(PCT_WIDTH + 2 + bar_min).max(1);
            painter.text(
                x,
                y,
                &truncate_chars(&disk.mount_point, label_w as usize),
                Style::default().fg(fg_color),
            );
            let pct_text = format!("{:.0}%", pct);
            painter.text(
                x + label_w + 1 + PCT_WIDTH.saturating_sub(pct_text.len() as u16),
                y,
                &pct_text,
                Style::default().fg(color).add_modifier(Modifier::BOLD),
            );
            let bar_w = inner.width.saturating_sub(label_w + 1 + PCT_WIDTH + 1);
            block_bar(
                &mut painter,
                x + label_w + 1 + PCT_WIDTH + 1,
                y,
                bar_w,
                pct,
                Style::default().fg(color),
            );
        } else {
            // Text-only compact row (`mount NN%`, truncated).
            painter.text(
                x,
                y,
                &truncate_chars(
                    &format!("{} {:.0}%", disk.mount_point, pct),
                    inner.width as usize,
                ),
                Style::default().fg(fg_color),
            );
        }
    }
}
