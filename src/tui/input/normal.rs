use crate::core::config::keybinding::Action;
use crate::core::state::save_config;
use crate::core::state::{AppState, InputMode};
use crossterm::event::{KeyCode, KeyEvent};

pub(super) fn handle_normal(state: &mut AppState, key: &KeyEvent, key_str: &str, ctrl_c: bool) {
    if ctrl_c {
        save_config(state);
        state.quit();
        return;
    }
    if key.code == KeyCode::Esc && state.preview_widget.take().is_some() {
        state.dismiss_notice();
        return;
    }
    // Direct command-bar shortcuts work regardless of config and
    // replace the old `/` process search.
    if key_str == "ctrl+p" || key_str == "/" {
        state.open_palette();
        state.input_mode = InputMode::CommandPalette;
        return;
    }
    // Give plugins a chance to consume keys only in Normal mode, so a
    // plugin key handler can never eat typing inside search/palette.
    let key_consumed = state
        .with_plugin_manager_mut(|mgr, this| mgr.handle_key(this, key_str))
        .unwrap_or(false);
    if key_consumed {
        return;
    }

    if cfg!(debug_assertions) && !key_str.is_empty() {
        eprintln!("[key] '{key_str}'");
    }

    if let Some(action) = state.keybindings.resolve(key_str) {
        match action {
            Action::Quit => {
                save_config(state);
                state.quit();
            }
            Action::Cancel if state.show_help => {
                state.toggle_help();
            }
            Action::OpenCommandPalette => {
                state.open_palette();
                state.input_mode = InputMode::CommandPalette;
            }
            _ => {
                state.execute_action(&action);
                if action.persists() {
                    save_config(state);
                }
            }
        }
    }
}
