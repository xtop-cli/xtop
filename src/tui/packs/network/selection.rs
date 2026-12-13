//! The `ifaces` selection.

use crate::core::plugin_contract::model::NetworkInfo;
use crate::tui::packs::shared::options::all_or_names;
use serde_json::Value;

/// Resolve the `ifaces` selection against the snapshot's networks.
///
/// `"all"`/absent → every network. A name list keeps only matching networks
/// (unknown entries are ignored); when nothing matches the widget falls back
/// to every network so it never goes blank.
pub(crate) fn resolve_selection<'a>(
    networks: &'a [NetworkInfo],
    opts: Option<&Value>,
) -> Vec<&'a NetworkInfo> {
    match opts.and_then(|o| all_or_names(o, "ifaces")) {
        None | Some(None) => networks.iter().collect(),
        Some(Some(names)) => {
            let selected: Vec<&NetworkInfo> = names
                .iter()
                .filter_map(|name| networks.iter().find(|n| n.name == *name))
                .collect();
            if selected.is_empty() {
                networks.iter().collect()
            } else {
                selected
            }
        }
    }
}
