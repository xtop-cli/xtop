use crate::core::addons;
use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;
use xtop_addon_api::AddonKind;

pub(super) fn build(state: &mut AppState) {
    state.palette.entries.push(PaletteEntry {
        label: "None (disable effects)".into(),
        action: Action::SelectEffect(None),
    });
    for addon in addons::list(AddonKind::Effect) {
        let active = state.effect.as_deref() == Some(addon.manifest.id.as_str());
        state.palette.entries.push(PaletteEntry {
            label: format!(
                "{} {} ({})",
                if active { "●" } else { "○" },
                addon.manifest.name,
                addon.manifest.id
            ),
            action: Action::SelectEffect(Some(addon.manifest.id.clone())),
        });
    }
}
