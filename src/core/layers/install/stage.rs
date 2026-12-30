use std::fs;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use xtop_layer_api::{LayerManifest, LayerRuntime};

use super::super::manifest::{safe_relative, InstalledLayer};
use super::super::paths;
use super::temp::temp_path;

/// Outcome of one layer install.
#[derive(Clone, Debug)]
pub(crate) struct InstallLayerReport {
    pub name: String,
    pub version: String,
    pub dir: PathBuf,
    pub built: bool,
}

/// Stage manifest + entrypoint bytes into `<config>/layers/<name>/` atomically.
pub(crate) fn stage_layer(
    manifest: &LayerManifest,
    manifest_bytes: &[u8],
    entry_bytes: &[u8],
    force: bool,
) -> Result<InstallLayerReport> {
    if manifest.name == paths::SYSTEM_LAYER {
        bail!("'system' is a built-in layer and cannot be installed");
    }
    if !paths::valid_name(&manifest.name) {
        bail!("invalid layer name '{}'", manifest.name);
    }
    let relative = manifest
        .entry
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("layer manifest has no entry"))?;
    let relative = safe_relative(relative)
        .ok_or_else(|| anyhow::anyhow!("entry '{relative}' must be relative"))?;
    let root = paths::layers_root();
    fs::create_dir_all(&root).with_context(|| format!("failed to create {}", root.display()))?;
    let dest = root.join(&manifest.name);
    if dest.exists() && !force {
        bail!(
            "layer '{}' is already installed; use --force to replace it",
            manifest.name
        );
    }
    let temp = temp_path(&format!("{}.tmp", manifest.name), &root);
    let staged = fs::create_dir_all(&temp)
        .and_then(|_| fs::write(temp.join("xtop-layer.json"), manifest_bytes))
        .and_then(|_| {
            let entry = temp.join(&relative);
            if let Some(parent) = entry.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&entry, entry_bytes)?;
            if manifest.runtime == LayerRuntime::Native {
                crate::core::addons::platform::ensure_executable(&entry)?;
            }
            Ok(())
        });
    if let Err(error) = staged {
        let _ = fs::remove_dir_all(&temp);
        bail!("failed to stage layer: {error}");
    }
    let check = InstalledLayer {
        manifest: manifest.clone(),
        dir: temp.clone(),
        entry: temp.join(&relative),
    };
    if let Err(error) = validate_staged(&check) {
        let _ = fs::remove_dir_all(&temp);
        bail!("failed to stage layer: {error}");
    }
    if dest.exists() {
        fs::remove_dir_all(&dest)
            .with_context(|| format!("failed to replace {}", dest.display()))?;
    }
    if let Err(error) = fs::rename(&temp, &dest) {
        let _ = fs::remove_dir_all(&temp);
        bail!("failed to install layer into {}: {error}", dest.display());
    }
    Ok(InstallLayerReport {
        name: manifest.name.clone(),
        version: manifest.version.clone(),
        dir: dest,
        built: false,
    })
}

fn validate_staged(layer: &InstalledLayer) -> Result<(), String> {
    let manifest = &layer.manifest;
    manifest.validate()?;
    if !layer.entry.is_file() {
        return Err("staged entry is missing".to_string());
    }
    Ok(())
}
