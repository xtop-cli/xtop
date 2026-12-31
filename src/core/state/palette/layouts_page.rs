use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;

pub(super) fn build(state: &mut AppState) {
    for (i, layout) in state.layout_defs.iter().enumerate() {
        state.palette.entries.push(PaletteEntry {
            label: layout.name.clone(),
            action: Action::SelectLayout(i),
        });
    }
}
