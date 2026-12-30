use crate::core::state::{AppState, InputMode};
use crossterm::event::KeyEvent;

use super::addon::handle_addon_action;
use super::key_event_to_str;
use super::normal::handle_normal;
use super::palette::handle_command_palette;
use super::search::handle_searching;

pub(crate) fn handle_key(state: &mut AppState, key: KeyEvent) {
    let key_str = key_event_to_str(&key);
    let ctrl_c = key_str == "ctrl+c";

    match state.input_mode {
        InputMode::Normal => handle_normal(state, &key, &key_str, ctrl_c),
        InputMode::Searching => handle_searching(state, &key, ctrl_c),
        InputMode::CommandPalette => handle_command_palette(state, &key, ctrl_c),
        InputMode::AddonAction => handle_addon_action(state, &key, ctrl_c),
    }
}
