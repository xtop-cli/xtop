use crate::core::state::AppState;
use crossterm::event::{KeyCode, KeyEvent};

pub(super) fn handle_searching(state: &mut AppState, key: &KeyEvent, ctrl_c: bool) {
    if ctrl_c || key.code == KeyCode::Esc {
        state.search_query.clear();
        state.end_search();
        return;
    }
    match key.code {
        KeyCode::Enter => {
            state.end_search();
        }
        KeyCode::Backspace => {
            state.search_pop_char();
        }
        KeyCode::Char(c) => {
            state.search_push_char(c);
        }
        _ => {}
    }
}
