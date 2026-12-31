use std::fs;
use std::path::PathBuf;

use crate::core::config;

use super::InstalledManifest;

/// Path of the installed-assets manifest.
pub fn installed_manifest_path() -> PathBuf {
    config::config_dir().join("assets.json")
}

/// Load the manifest; a missing or invalid file yields an empty manifest.
pub fn load() -> InstalledManifest {
    let Ok(data) = fs::read_to_string(installed_manifest_path()) else {
        return InstalledManifest::default();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub(super) fn save(manifest: &InstalledManifest) -> anyhow::Result<()> {
    let path = installed_manifest_path();
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("invalid manifest path"))?;
    fs::create_dir_all(parent)
        .map_err(|error| anyhow::anyhow!("failed to create {}: {error}", parent.display()))?;
    let data = serde_json::to_string_pretty(manifest)
        .map_err(|error| anyhow::anyhow!("failed to encode installed manifest: {error}"))?;
    let tmp = parent.join(format!(".assets.json.tmp-{}", std::process::id()));
    fs::write(&tmp, data)
        .map_err(|error| anyhow::anyhow!("failed to write {}: {error}", tmp.display()))?;
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|error| anyhow::anyhow!("failed to replace {}: {error}", path.display()))?;
    }
    fs::rename(&tmp, &path)
        .map_err(|error| anyhow::anyhow!("failed to move {}: {error}", path.display()))?;
    Ok(())
}
