//! Processes header row painting.

use crate::tui::packs::shared::processes::{Column, CpuColumns};
use crate::tui::packs::shared::util::Painter;
use ratatui::prelude::*;

use crate::tui::packs::processes::options::Segment;

/// Paint the accent header row with sort marker only in the sorted cell,
/// plus the dim column separators.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_header(
    painter: &mut Painter,
    inner: Rect,
    segments: &[Segment],
    mode: CpuColumns,
    sorted_col: Option<Column>,
    direction: &str,
    content_w: u16,
    accent: Color,
    dim: Color,
) {
    // --- header row (accent, bold; sort marker only in the sorted cell) -----
    for seg in segments {
        let label = seg.col.label(mode);
        // The spark column header only fits its wider layouts.
        let label = if seg.col == Column::Spark && seg.width < label.len() as u16 {
            ""
        } else {
            label
        };
        let col_text = if Some(seg.col) == sorted_col {
            format!("{label} {direction}")
        } else {
            label.to_string()
        };
        let label_x = seg.x + seg.width.saturating_sub(col_text.len() as u16);
        painter.text(
            label_x,
            inner.y,
            &col_text,
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        );
    }
    for seg in segments.iter().take(segments.len().saturating_sub(1)) {
        let sep_x = seg.x + seg.width;
        if sep_x < inner.x + content_w {
            painter.put(sep_x, inner.y, '│', Style::default().fg(dim));
        }
    }
}
