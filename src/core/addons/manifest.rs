//! Installed addon manifests and entrypoint resolution.

use std::fs;
use std::path::{Component, Path, PathBuf};

use super::contract::{AddonManifest, AddonProtocol};

use crate::core::addons::platform;

/// An addon directory with its validated manifest and resolved entrypoint.
#[derive(Clone, Debug)]
pub(crate) struct InstalledAddon {
    pub manifest: AddonManifest,
    pub dir: PathBuf,
    pub entrypoint: Option<PathBuf>,
}

/// Read and validate `<dir>/manifest.json`.
pub(crate) fn read(dir: &Path) -> Result<InstalledAddon, String> {
    let manifest_path = dir.join("manifest.json");
    let text = fs::read_to_string(&manifest_path)
        .map_err(|error| format!("failed to read {}: {error}", manifest_path.display()))?;
    let manifest: AddonManifest = serde_json::from_str(&text)
        .map_err(|error| format!("invalid {}: {error}", manifest_path.display()))?;
    InstalledAddon::new(manifest, dir.to_path_buf())
}

impl InstalledAddon {
    /// Validate a manifest and resolve its entrypoint inside `dir`.
    pub(crate) fn new(manifest: AddonManifest, dir: PathBuf) -> Result<Self, String> {
        manifest.validate()?;
        let entrypoint = match manifest.entrypoint.as_deref() {
            Some(relative) => Some(resolve_entrypoint(&dir, relative, manifest.protocol)?),
            None => None,
        };
        Ok(Self {
            manifest,
            dir,
            entrypoint,
        })
    }
}

/// A safe relative path for a manifest entrypoint.
pub(crate) fn safe_relative(value: &str) -> Option<PathBuf> {
    let path = Path::new(value);
    if path
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
    {
        Some(path.to_path_buf())
    } else {
        None
    }
}

fn resolve_entrypoint(
    dir: &Path,
    relative: &str,
    protocol: AddonProtocol,
) -> Result<PathBuf, String> {
    let relative = safe_relative(relative).ok_or_else(|| {
        format!("entrypoint '{relative}' must be a relative path inside the addon")
    })?;
    let path = dir.join(relative);
    let metadata = fs::metadata(&path)
        .map_err(|error| format!("entrypoint {} is missing: {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("entrypoint {} is not a file", path.display()));
    }
    if protocol == AddonProtocol::ProcessJsonV1 && !platform::is_executable(&metadata) {
        return Err(format!("entrypoint {} is not executable", path.display()));
    }
    Ok(path)
}
