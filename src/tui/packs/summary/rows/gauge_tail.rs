//! Gauge row right-aligned detail or tail.

use crate::tui::packs::shared::util::{truncate_chars, Painter};
use ratatui::prelude::*;

/// Right-aligned detail (dim) or tail (fg) when the bar keeps 6 cells;
/// returns the bar end after reserving the tail.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_tail(
    painter: &mut Painter,
    y: u16,
    bar_x: u16,
    mut end: u16,
    detail: Option<&str>,
    tail: Option<&str>,
    dim: Color,
    fg_color: Color,
) -> u16 {
    let show_detail = detail.is_some_and(|d| {
        let w = d.len() as u16;
        w > 0 && bar_x + 6 + 1 + w <= end
    });
    let show_tail = !show_detail
        && tail.is_some_and(|t| {
            let w = t.len() as u16;
            w > 0 && bar_x + 6 + 1 + w <= end
        });
    if show_detail {
        let text = detail.unwrap_or("");
        let w = text.len() as u16;
        painter.text(
            end - w,
            y,
            &truncate_chars(text, w as usize),
            Style::default().fg(dim),
        );
        end = end.saturating_sub(w + 1);
    } else if show_tail {
        let text = tail.unwrap_or("");
        let w = text.len() as u16;
        painter.text(
            end - w,
            y,
            &truncate_chars(text, w as usize),
            Style::default().fg(fg_color),
        );
        end = end.saturating_sub(w + 1);
    }
    end
}
