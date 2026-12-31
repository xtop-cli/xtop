use crate::core::addons::{self, paths};
use crate::core::config::keybinding::Action;
use crate::core::state::view::PaletteEntry;
use crate::core::state::AppState;
use xtop_addon_api::AddonKind;

pub(super) fn build(state: &mut AppState) {
    let mut found = false;
    for kind in paths::EXECUTABLE {
        for addon in addons::list(kind) {
            found = true;
            let id = addon.manifest.id.clone();
            let action = match kind {
                AddonKind::Plugin | AddonKind::Extension => {
                    Action::OpenAddon(kind.dir_name().to_string(), id)
                }
                AddonKind::Effect => Action::SelectEffect(Some(id)),
                AddonKind::Widget => Action::PreviewWidget(id),
                _ => Action::Noop,
            };
            state.palette.entries.push(PaletteEntry {
                label: format!(
                    "{} · {} ({})",
                    kind_label(kind),
                    addon.manifest.name,
                    addon.manifest.id
                ),
                action,
            });
        }
    }
    if !found {
        state.palette.entries.push(PaletteEntry {
            label: "(no runtime addons installed)".into(),
            action: Action::Noop,
        });
    }
}

fn kind_label(kind: AddonKind) -> &'static str {
    match kind {
        AddonKind::Plugin => "Plugin",
        AddonKind::Effect => "Effect",
        AddonKind::Widget => "Widget",
        AddonKind::Extension => "Extension",
        AddonKind::Layout => "Layout",
        AddonKind::Theme => "Theme",
    }
}
