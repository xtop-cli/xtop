use std::path::PathBuf;

use xtop_addon_api::AddonKind;

/// Outcome of one addon install.
#[derive(Clone, Debug)]
pub(crate) struct InstallReport {
    pub kind: AddonKind,
    pub id: String,
    pub name: String,
    pub dir: PathBuf,
}

/// One removed addon directory.
#[derive(Clone, Debug)]
pub(crate) struct RemovedAddon {
    pub kind: AddonKind,
    pub dir: PathBuf,
}
