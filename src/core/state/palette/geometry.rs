use ratatui::layout::Rect;

use crate::core::state::AppState;

/// Centered frame used by the command bar. Kept separate so the renderer and
/// the regression test agree on the cleared region.
pub(crate) fn popup_area(area: Rect) -> Rect {
    let width = (area.width as f64 * 0.6).min(60.0) as u16;
    let height = (area.height as f64 * 0.6).min(30.0) as u16;
    Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    }
}

/// Area occupied by the filtered list; mouse hit-testing uses this.
pub(crate) fn list_area(area: Rect) -> Rect {
    let popup = popup_area(area);
    Rect {
        x: popup.x + 1,
        y: popup.y + 4,
        width: popup.width.saturating_sub(2),
        height: popup.height.saturating_sub(5),
    }
}

/// Map a terminal row inside [`list_area`] to a filtered palette index.
pub(crate) fn row_index(state: &AppState, area: Rect, row: u16) -> Option<usize> {
    let list = list_area(area);
    let row = row.checked_sub(list.y)? as usize;
    if row >= list.height as usize {
        return None;
    }
    let viewport = list.height as usize;
    let offset = state
        .palette
        .selected
        .saturating_sub(viewport.saturating_sub(1));
    (offset + row < state.palette.filtered.len()).then_some(offset + row)
}
