//! Name cell painting with search highlighting.

use crate::tui::packs::shared::util::Painter;
use ratatui::prelude::*;

/// Paint the Name cell with the search highlight: the query substring (case
/// folded, as the kernel filters) gets accent background + theme-bg fg (the
/// inverse on the selected row). Cells keep the row's fill style otherwise.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_name(
    painter: &mut Painter,
    x: u16,
    y: u16,
    shown: &str,
    raw: &str,
    query: &str,
    accent: Color,
    bg: Color,
    fg: Color,
    is_selected: bool,
) {
    let mut highlight: Option<(usize, usize)> = None;
    if !query.is_empty() {
        let lower = raw.to_lowercase();
        let q = query.to_lowercase();
        // Multibyte guard: when case folding changed the byte length the
        // offsets would not map; skip the highlight (plain name still shows).
        if q.len() == query.len() && lower.len() == raw.len() {
            if let Some(start) = lower.find(&q) {
                highlight = Some((start, start + q.len()));
            }
        }
    }
    for (i, ch) in shown.chars().enumerate() {
        let in_match = highlight.is_some_and(|(s, e)| i >= s && i < e);
        let style = if in_match {
            if is_selected {
                Style::default()
                    .fg(accent)
                    .bg(bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(bg)
                    .bg(accent)
                    .add_modifier(Modifier::BOLD)
            }
        } else if is_selected {
            Style::default().fg(bg).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(fg)
        };
        painter.put(x + i as u16, y, ch, style);
    }
}
