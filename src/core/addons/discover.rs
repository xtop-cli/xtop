//! Discover installed addons under the config directory.

use std::fs;

use super::contract::AddonKind;

use crate::core::addons::manifest;
use crate::core::addons::paths;
use crate::core::addons::InstalledAddon;

/// List valid installed addons of one kind, sorted by id.
pub(crate) fn list(kind: AddonKind) -> Vec<InstalledAddon> {
    let root = paths::root(kind);
    let entries = match fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            eprintln!("[xtop] failed to read {}: {error}", root.display());
            return Vec::new();
        }
    };
    let mut addons = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        match manifest::read(&dir) {
            Ok(addon) if addon.manifest.kind == kind => addons.push(addon),
            Ok(_) => eprintln!(
                "[xtop] skipping addon {}: manifest kind is not {}",
                dir.display(),
                kind.dir_name()
            ),
            Err(error) => eprintln!("[xtop] skipping addon {}: {error}", dir.display()),
        }
    }
    addons.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    addons
}

/// Find an installed executable addon by id, searching every runtime kind.
pub(crate) fn find(id: &str) -> Option<InstalledAddon> {
    for kind in paths::EXECUTABLE {
        if let Some(addon) = list(kind).into_iter().find(|addon| addon.manifest.id == id) {
            return Some(addon);
        }
    }
    None
}
