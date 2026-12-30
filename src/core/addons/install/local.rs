use std::fs;

use anyhow::Result;

use crate::core::addons::source;
use xtop_addon_api::AddonKind;

use super::InstallReport;

/// Install a local path or git repository as a runtime addon.
///
/// When `expected_kind` is set, the manifest must declare that kind; the
/// check runs before any build or staging so a mismatched source cannot
/// touch the addon roots.
pub(crate) fn install_source(
    source: &str,
    force: bool,
    expected_kind: Option<AddonKind>,
) -> Result<InstallReport> {
    let (root, clone) = source::root(source)?;
    let result = source::from_source(&root, force, expected_kind);
    if let Some(clone) = clone {
        let _ = fs::remove_dir_all(clone);
    }
    result
}
