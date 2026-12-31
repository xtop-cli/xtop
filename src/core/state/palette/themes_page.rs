use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;

pub(super) fn build(state: &mut AppState) {
    for (i, theme) in state.themes.iter().enumerate() {
        state.palette.entries.push(PaletteEntry {
            label: theme.name.clone(),
            action: Action::SelectTheme(i),
        });
    }
}
