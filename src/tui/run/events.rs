use crate::core::state::{AppState, InputMode};
use crate::tui::input::handle_key;
use crate::tui::mouse::handle_mouse;
use crossterm::event::{Event, KeyEventKind};
use ratatui::layout::Rect;

pub(super) fn dispatch(state: &mut AppState, event: Event, frame_area: Rect) {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => {
            handle_key(state, key);
        }
        Event::Paste(text) => {
            // Bracketed paste: insert as text in the current input.
            match state.input_mode {
                InputMode::Searching => {
                    for c in text.chars() {
                        state.search_push_char(c);
                    }
                }
                InputMode::CommandPalette => {
                    state.palette.query.push_str(&text);
                    state.palette_filter();
                }
                InputMode::AddonAction => {
                    state.addon_input.push_str(&text);
                }
                InputMode::Normal => {}
            }
        }
        Event::Mouse(mouse) => handle_mouse(state, mouse, frame_area),
        // Resize triggers a redraw on the next loop iteration
        // (ratatui re-measures inside `draw`).
        _ => {}
    }
}
