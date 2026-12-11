//! Addon directory roots and id/kind helpers under the config directory.

use std::path::PathBuf;

use super::contract::AddonKind;

use crate::core::config::config_dir;

/// Addon kinds that hold executable addons.
pub(crate) const EXECUTABLE: [AddonKind; 4] = [
    AddonKind::Plugin,
    AddonKind::Effect,
    AddonKind::Widget,
    AddonKind::Extension,
];

/// Every addon kind; theme and layout come first for path output.
pub(crate) const ALL: [AddonKind; 6] = [
    AddonKind::Theme,
    AddonKind::Layout,
    AddonKind::Plugin,
    AddonKind::Effect,
    AddonKind::Widget,
    AddonKind::Extension,
];

/// Root directory for one addon kind.
pub(crate) fn root(kind: AddonKind) -> PathBuf {
    config_dir().join(kind.dir_name())
}

/// Directory of one installed addon.
pub(crate) fn addon_dir(kind: AddonKind, id: &str) -> PathBuf {
    root(kind).join(id)
}

/// Whether an id is a single safe path segment.
pub(crate) fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Parse a kind from its directory name.
pub(crate) fn parse_kind(value: &str) -> Option<AddonKind> {
    match value {
        "plugin" | "plugins" => Some(AddonKind::Plugin),
        "effect" | "effects" => Some(AddonKind::Effect),
        "widget" | "widgets" => Some(AddonKind::Widget),
        "layout" | "layouts" => Some(AddonKind::Layout),
        "theme" | "themes" => Some(AddonKind::Theme),
        "extension" | "extensions" => Some(AddonKind::Extension),
        _ => None,
    }
}
