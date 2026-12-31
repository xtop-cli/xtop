use crate::core::state::PalettePage;
use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

use super::support::state;

#[test]
fn mouse_opens_the_palette_and_clicks_a_row() {
    use crate::core::state::palette;
    use crate::tui::mouse::handle_mouse;
    use ratatui::layout::Rect;
    let mut state = state();
    let area = Rect::new(0, 0, 80, 24);
    let list = palette::list_area(area);
    let event = |kind, column, row| MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    };
    handle_mouse(
        &mut state,
        event(MouseEventKind::Up(MouseButton::Left), 4, 4),
        area,
    );
    assert!(state.palette.open);
    handle_mouse(
        &mut state,
        event(MouseEventKind::Down(MouseButton::Left), list.x + 2, list.y),
        area,
    );
    handle_mouse(
        &mut state,
        event(MouseEventKind::Up(MouseButton::Left), list.x + 2, list.y),
        area,
    );
    assert_eq!(state.palette.page, PalettePage::Addons);
}
