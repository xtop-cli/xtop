//! Processes data rows painting.

use crate::core::pack::glyph::{to_color, ChartCharset};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{Painter, ROLE_BG};
use ratatui::prelude::*;
use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::options::Segment;
use crate::tui::packs::processes::paint::paint_cell;
use crate::tui::packs::processes::tree::TreeEntry;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_rows(
    painter: &mut Painter,
    state: &dyn WidgetState,
    inner: Rect,
    items: &[&ProcessInfo],
    entries: &[TreeEntry],
    segments: &[Segment],
    start: usize,
    view_h: u16,
    content_w: u16,
    selected: Option<u32>,
    cores: usize,
    charset: ChartCharset,
    query: &str,
    accent: Color,
    bg: Color,
    fg: Color,
    dim: Color,
    zebra: bool,
    spark_w: u16,
) {
    // --- data rows -----------------------------------------------------------
    for row in 0..view_h {
        let item_idx = start + row as usize;
        if item_idx >= entries.len() {
            break;
        }
        let entry = &entries[item_idx];
        let p = items[entry.index];
        let is_selected = selected == Some(p.pid);
        let y = inner.y + 1 + row;
        let zebra_row = zebra && (start + row as usize) % 2 == 1;
        // Full-width row background (selection / zebra coverage).
        let (row_bg, fill_style) = if is_selected {
            (
                accent,
                Style::default()
                    .fg(bg)
                    .bg(accent)
                    .add_modifier(Modifier::BOLD),
            )
        } else if zebra_row {
            (dim, Style::default().fg(fg).bg(dim))
        } else {
            let bg = to_color(state.theme_palette()[ROLE_BG]);
            (bg, Style::default().fg(fg).bg(bg))
        };
        painter.fill(Rect::new(inner.x, y, content_w, 1), fill_style);
        for seg in segments {
            paint_cell(
                painter,
                state,
                seg,
                y,
                p,
                query,
                cores,
                charset,
                spark_w,
                accent,
                bg,
                fg,
                row_bg,
                is_selected,
                &entry.prefix,
            );
        }
        // Separators between the data columns (over the row background).
        for seg in segments.iter().take(segments.len().saturating_sub(1)) {
            let sep_x = seg.x + seg.width;
            if sep_x < inner.x + content_w {
                painter.put(sep_x, y, '│', Style::default().fg(dim));
            }
        }
    }
}
