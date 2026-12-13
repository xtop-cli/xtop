//! The `disks` selection.

use crate::core::plugin_contract::model::DiskInfo;
use crate::tui::packs::shared::options::all_or_names;
use serde_json::Value;

/// Resolve the `disks` selection against the snapshot's mounts.
///
/// `"all"`/absent → every mount. A list keeps only exact mount-point matches
/// (unknown entries are ignored); when nothing matches the widget falls back
/// to every mount so it never goes blank.
pub(crate) fn resolve_selection<'a>(
    disks: &'a [DiskInfo],
    opts: Option<&Value>,
) -> Vec<&'a DiskInfo> {
    match opts.and_then(|o| all_or_names(o, "disks")) {
        None | Some(None) => disks.iter().collect(),
        Some(Some(names)) => {
            let selected: Vec<&DiskInfo> = names
                .iter()
                .filter_map(|mount| disks.iter().find(|d| d.mount_point == *mount))
                .collect();
            if selected.is_empty() {
                disks.iter().collect()
            } else {
                selected
            }
        }
    }
}
