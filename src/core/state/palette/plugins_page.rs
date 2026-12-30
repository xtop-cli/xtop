use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;

pub(super) fn build(state: &mut AppState) {
    let plugins = state.plugin_infos();
    if plugins.is_empty() {
        state.palette.entries.push(PaletteEntry {
            label: "(no plugins registered)".into(),
            action: Action::Noop,
        });
    } else {
        for plugin in plugins {
            state.palette.entries.push(PaletteEntry {
                label: format!(
                    "{} {} ({})",
                    if plugin.enabled { "Disable" } else { "Enable" },
                    plugin.name,
                    plugin.id
                ),
                action: Action::TogglePlugin(plugin.id),
            });
        }
    }
}
