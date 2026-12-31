//! Mouse routing: clickable palette rows, widget previews and scrolling.

use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

use crate::core::state::palette;
use crate::core::state::{AppState, InputMode};

pub(crate) fn handle_mouse(state: &mut AppState, mouse: MouseEvent, area: Rect) {
    let click = matches!(
        mouse.kind,
        MouseEventKind::Down(MouseButton::Left) | MouseEventKind::Up(MouseButton::Left)
    );
    if state.show_help {
        if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
            state.show_help = false;
        }
    } else if state.input_mode == InputMode::CommandPalette {
        palette_mouse(state, mouse, area);
    } else if state.input_mode == InputMode::AddonAction {
        if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
            state.addon_input.clear();
            state.addon_target = None;
            state.input_mode = InputMode::Normal;
        }
    } else if state.preview_widget.is_some() {
        if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
            state.preview_widget = None;
            state.dismiss_notice();
        }
    } else if click && state.notice.is_some() {
        if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
            state.dismiss_notice();
        }
    } else {
        match mouse.kind {
            MouseEventKind::ScrollUp => state.process_select_prev(),
            MouseEventKind::ScrollDown => state.process_select_next(),
            MouseEventKind::Up(MouseButton::Left) => {
                state.open_palette();
                state.input_mode = InputMode::CommandPalette;
            }
            _ => {}
        }
    }
}

fn palette_mouse(state: &mut AppState, mouse: MouseEvent, area: Rect) {
    let popup = palette::popup_area(area);
    let list = palette::list_area(area);
    let inside = |rect: Rect, column: u16, row: u16| {
        column >= rect.x && column < rect.right() && row >= rect.y && row < rect.bottom()
    };
    match mouse.kind {
        MouseEventKind::ScrollUp => state.palette_select_prev(),
        MouseEventKind::ScrollDown => state.palette_select_next(),
        MouseEventKind::Down(MouseButton::Left) => {
            if inside(list, mouse.column, mouse.row) {
                if let Some(index) = palette::row_index(state, area, mouse.row) {
                    state.palette_select_filtered(index);
                    state.palette.pressed = Some(mouse.row as usize);
                }
            }
        }
        MouseEventKind::Up(MouseButton::Left) => {
            if inside(list, mouse.column, mouse.row) {
                if let Some(index) = palette::row_index(state, area, mouse.row) {
                    state.palette_select_filtered(index);
                }
                if state.palette.pressed == Some(mouse.row as usize) {
                    state.activate_palette_selection();
                }
            } else if !inside(popup, mouse.column, mouse.row) {
                state.close_palette();
            }
            state.palette.pressed = None;
        }
        _ => {}
    }
}
