//! Compact and text-only storage rows.

use crate::tui::packs::shared::util::{block_bar, truncate_chars, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::DiskInfo;

use super::layout::{PCT_WIDTH, TEXT_ONLY_MAX};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_compact_row(
    painter: &mut Painter,
    inner: Rect,
    x: u16,
    y: u16,
    disk: &DiskInfo,
    pct: f64,
    color: Color,
    fg_color: Color,
) {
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
            painter,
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
