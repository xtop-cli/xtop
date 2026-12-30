use crate::core::state::{AppState, PalettePage};
use crossterm::event::{KeyCode, KeyEvent};

pub(super) fn handle_command_palette(state: &mut AppState, key: &KeyEvent, ctrl_c: bool) {
    let is_main = state.palette.page == PalettePage::Main;
    if ctrl_c || key.code == KeyCode::Esc {
        state.close_palette();
        return;
    }
    match key.code {
        KeyCode::Enter => {
            state.activate_palette_selection();
        }
        KeyCode::Down => {
            state.palette_select_next();
        }
        KeyCode::Up => {
            state.palette_select_prev();
        }
        KeyCode::Char(c) => {
            state.palette.query.push(c);
            state.palette_filter();
        }
        KeyCode::Backspace => {
            if state.palette.query.is_empty() && !is_main {
                let back = if state.palette.page == PalettePage::AddonActions {
                    PalettePage::Addons
                } else {
                    PalettePage::Main
                };
                state.palette_navigate_to(back);
            } else {
                state.palette.query.pop();
                state.palette_filter();
            }
        }
        _ => {}
    }
}
