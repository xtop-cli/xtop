use crate::core::state::{AppState, InputMode};
use crossterm::event::{KeyCode, KeyEvent};

pub(super) fn handle_addon_action(state: &mut AppState, key: &KeyEvent, ctrl_c: bool) {
    if ctrl_c || key.code == KeyCode::Esc {
        state.addon_input.clear();
        state.addon_target = None;
        state.input_mode = InputMode::Normal;
        return;
    }
    match key.code {
        KeyCode::Enter => state.submit_addon_input(),
        KeyCode::Backspace => {
            state.addon_input.pop();
        }
        KeyCode::Char(c) => state.addon_input.push(c),
        _ => {}
    }
}
