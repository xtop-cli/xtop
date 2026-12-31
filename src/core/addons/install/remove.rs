use std::fs;

use anyhow::{bail, Context, Result};

use crate::core::addons::paths;
use xtop_addon_api::AddonKind;

use super::RemovedAddon;

/// Remove an addon by id from every executable kind.
pub(crate) fn remove(id: &str) -> Result<Vec<RemovedAddon>> {
    if !paths::valid_id(id) {
        bail!("invalid addon id '{id}'");
    }
    let mut removed = Vec::new();
    for kind in paths::EXECUTABLE {
        if let Some(item) = remove_one(kind, id)? {
            removed.push(item);
        }
    }
    if removed.is_empty() {
        bail!("no executable addon named '{id}'");
    }
    Ok(removed)
}

/// Remove one addon from a single kind, leaving other kinds untouched.
pub(crate) fn remove_kind(kind: AddonKind, id: &str) -> Result<RemovedAddon> {
    if !paths::valid_id(id) {
        bail!("invalid addon id '{id}'");
    }
    remove_one(kind, id)?
        .ok_or_else(|| anyhow::anyhow!("no {} addon named '{id}'", kind.dir_name()))
}

fn remove_one(kind: AddonKind, id: &str) -> Result<Option<RemovedAddon>> {
    let dir = paths::addon_dir(kind, id);
    if !dir.is_dir() {
        return Ok(None);
    }
    fs::remove_dir_all(&dir).with_context(|| format!("failed to remove {}", dir.display()))?;
    Ok(Some(RemovedAddon { kind, dir }))
}
