use crate::core::addons;
use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;
use xtop_addon_api::AddonKind;

pub(super) fn build(state: &mut AppState) {
    let widgets = addons::list(AddonKind::Widget);
    if widgets.is_empty() {
        state.palette.entries.push(PaletteEntry {
            label: "(no widget addons installed)".into(),
            action: Action::Noop,
        });
    } else {
        for addon in widgets {
            let id = addon.manifest.id.clone();
            state.palette.entries.push(PaletteEntry {
                label: format!("Preview {} ({id})", addon.manifest.name),
                action: Action::PreviewWidget(id),
            });
        }
    }
}
