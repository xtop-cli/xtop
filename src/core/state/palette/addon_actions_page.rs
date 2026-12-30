use crate::core::addons::{self, metadata};
use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;

pub(super) fn build(state: &mut AppState) {
    let mut ready = false;
    if let Some((kind, id)) = state.palette.addon.clone() {
        if let Some(addon) = addons::find(&id) {
            if addon.manifest.kind.dir_name() != kind {
                state.palette.entries.push(PaletteEntry {
                    label: format!("({id} changed addon kind; reopen Addons)"),
                    action: Action::Noop,
                });
            } else {
                ready = true;
                let actions = metadata::actions(&addon);
                for action in actions {
                    let suffix = if action.description.is_empty() {
                        String::new()
                    } else {
                        format!(" — {}", action.description)
                    };
                    state.palette.entries.push(PaletteEntry {
                        label: format!("{}{suffix}", action.name),
                        action: Action::RunAddonAction(kind.clone(), id.clone(), action.name),
                    });
                }
                state.palette.entries.push(PaletteEntry {
                    label: "Custom action…".into(),
                    action: Action::CustomAddonAction,
                });
            }
        } else {
            state.palette.entries.push(PaletteEntry {
                label: format!("({id} is no longer installed)"),
                action: Action::Noop,
            });
        }
    }
    if !ready && state.palette.addon.is_none() {
        state.palette.entries.push(PaletteEntry {
            label: "(no addon selected)".into(),
            action: Action::Noop,
        });
    }
}
