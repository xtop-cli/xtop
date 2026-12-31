use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;

pub(super) fn build(state: &mut AppState) {
    state.palette.entries.push(PaletteEntry {
        label: "Addons →".into(),
        action: Action::NavigateAddons,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Effects →".into(),
        action: Action::NavigateEffects,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Widgets (preview) →".into(),
        action: Action::NavigateWidgets,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Themes →".into(),
        action: Action::NavigateThemes,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Layouts →".into(),
        action: Action::NavigateLayouts,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Toggle Fullscreen".into(),
        action: Action::ToggleFullscreen,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Cycle Fullscreen Widget".into(),
        action: Action::CycleFullscreen,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Plugins →".into(),
        action: Action::NavigatePlugins,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Processes (filter) →".into(),
        action: Action::Search,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Toggle Help".into(),
        action: Action::ToggleHelp,
    });
    state.palette.entries.push(PaletteEntry {
        label: format!(
            "Sort: {} {}",
            state.process_sort.label(),
            if state.process_sort_desc {
                "▼"
            } else {
                "▲"
            }
        ),
        action: Action::SortByCpu,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Random Theme".into(),
        action: Action::RandomTheme,
    });
    state.palette.entries.push(PaletteEntry {
        label: "Exit".into(),
        action: Action::Quit,
    });
}
