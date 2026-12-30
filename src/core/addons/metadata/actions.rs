use std::fs;
use std::path::Path;

use crate::core::addons::InstalledAddon;
use xtop_addon_api::AddonKind;

use super::model::AddonAction;
use super::parse::parse;

/// Declared actions for one installed addon.
///
/// Widget addons get the three kernel-supported WASM actions when the
/// manifest does not declare any, so clicking a widget in the TUI still has
/// something useful to run.
pub(crate) fn actions(addon: &InstalledAddon) -> Vec<AddonAction> {
    let mut actions = read(&addon.dir);
    if actions.is_empty() && addon.manifest.kind == AddonKind::Widget {
        actions = vec![
            action("status", "Show widget status"),
            action("render", "Dump the last draw list"),
            action("reload", "Reload the WASM module"),
        ];
    }
    actions
}

fn action(name: &str, description: &str) -> AddonAction {
    AddonAction {
        name: name.to_string(),
        description: description.to_string(),
        params: String::new(),
    }
}

/// Read declared actions from `<dir>/manifest.json`; malformed or absent
/// metadata yields an empty list.
fn read(dir: &Path) -> Vec<AddonAction> {
    let Ok(text) = fs::read_to_string(dir.join("manifest.json")) else {
        return Vec::new();
    };
    parse(&text)
}
