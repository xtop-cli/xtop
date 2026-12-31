use crate::bootstrap::load_layout_defs;
use crate::core::config::persisted_selection;
use crate::core::state::AppState;
use crate::core::theme::load_all_themes;

/// Apply theme and layout changes persisted by another process.
///
/// The CLI writes `config.json`; polling it at tick boundaries gives live sync
/// without IPC. Newly downloaded assets are reloaded when the persisted name
/// is not in the current state, so `theme download`/`layout download` followed
/// by `set` works against a running TUI.
pub(super) fn sync_external_state(state: &mut AppState) {
    let Some(selection) = persisted_selection() else {
        return;
    };
    if selection.theme != state.current_theme.name && !state.set_theme_by_name(&selection.theme) {
        state.themes = load_all_themes();
        let _ = state.set_theme_by_name(&selection.theme);
    }
    if !selection.layout.is_empty()
        && selection.layout != state.current_layout_name()
        && !state.set_layout_by_name(&selection.layout)
    {
        state.layout_defs = load_layout_defs();
        let _ = state.set_layout_by_name(&selection.layout);
    }
}
