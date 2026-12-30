//! Installed layer manifest loading and entrypoint resolution.

use std::fs;
use std::path::{Component, Path, PathBuf};

use xtop_layer_api::{LayerManifest, LayerRuntime};

/// One installed layer directory with validated manifest and entrypoint.
#[derive(Clone, Debug)]
pub(crate) struct InstalledLayer {
    pub manifest: LayerManifest,
    pub dir: PathBuf,
    pub entry: PathBuf,
}

/// Validate that an entrypoint is a relative path inside the layer directory.
pub(crate) fn safe_relative(value: &str) -> Option<PathBuf> {
    let path = Path::new(value);
    if value.trim().is_empty() {
        return None;
    }
    if path
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
    {
        Some(path.to_path_buf())
    } else {
        None
    }
}

/// Read and validate `<dir>/xtop-layer.json` and resolve its entrypoint.
pub(crate) fn load(dir: &Path) -> Result<InstalledLayer, String> {
    let manifest_path = dir.join("xtop-layer.json");
    let text = fs::read_to_string(&manifest_path)
        .map_err(|error| format!("failed to read {}: {error}", manifest_path.display()))?;
    let manifest: LayerManifest = serde_json::from_str(&text)
        .map_err(|error| format!("invalid {}: {error}", manifest_path.display()))?;
    manifest.validate()?;
    let dir_name = dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("invalid layer directory {}", dir.display()))?;
    if manifest.name != dir_name {
        return Err(format!(
            "manifest name '{}' does not match directory '{}'",
            manifest.name, dir_name
        ));
    }
    let relative = manifest
        .entry
        .as_deref()
        .ok_or_else(|| "layer manifest has no entry".to_string())?;
    let relative = safe_relative(relative)
        .ok_or_else(|| format!("entry '{relative}' must be a relative path"))?;
    let entry = dir.join(relative);
    let metadata = fs::metadata(&entry)
        .map_err(|error| format!("entry {} is missing: {error}", entry.display()))?;
    if !metadata.is_file() {
        return Err(format!("entry {} is not a file", entry.display()));
    }
    if manifest.runtime == LayerRuntime::Native
        && !crate::core::addons::platform::is_executable(&metadata)
    {
        return Err(format!("entry {} is not executable", entry.display()));
    }
    Ok(InstalledLayer {
        manifest,
        dir: dir.to_path_buf(),
        entry,
    })
}
