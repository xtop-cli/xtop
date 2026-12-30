//! Action summaries shown in addon listings.

use crate::core::addons;

pub(crate) fn addon_actions_label(addon: &addons::InstalledAddon) -> String {
    let actions = addons::metadata::actions(addon);
    if actions.is_empty() {
        return String::new();
    }
    let names: Vec<&str> = actions.iter().map(|action| action.name.as_str()).collect();
    format!(" [actions: {}]", names.join(", "))
}
