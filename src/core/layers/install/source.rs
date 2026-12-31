use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};
use xtop_layer_api::LayerRuntime;

use super::super::manifest::safe_relative;
use super::binary::{built_entry, read_manifest_file};
use super::resolve::ResolvedSource;
use super::stage::{stage_layer, InstallLayerReport};

/// Build (when a Cargo project is present) and stage a layer source tree.
pub(crate) fn install_from_source(
    source: &ResolvedSource,
    force: bool,
) -> Result<InstallLayerReport> {
    let result = install_root(&source.root, force);
    if let Some(cleanup) = &source.cleanup {
        let _ = fs::remove_dir_all(cleanup);
    }
    result
}

fn install_root(root: &Path, force: bool) -> Result<InstallLayerReport> {
    let (manifest, manifest_bytes) = read_manifest_file(root)?;
    let relative = manifest
        .entry
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("layer '{}' has no entry", manifest.name))?;
    let relative = safe_relative(relative)
        .ok_or_else(|| anyhow::anyhow!("entry '{relative}' must be relative"))?;
    let (entry_path, built) = resolve_entry(root, &manifest)?;
    if !entry_path.is_file() {
        bail!("entry {} is missing", entry_path.display());
    }
    let bytes = fs::read(&entry_path)
        .with_context(|| format!("failed to read {}", entry_path.display()))?;
    let mut report = stage_layer(&manifest, &manifest_bytes, &bytes, force)?;
    report.built = built;
    let dest_entry = report.dir.join(&relative);
    if !dest_entry.is_file() {
        bail!("installed entry is missing at {}", dest_entry.display());
    }
    Ok(report)
}

fn resolve_entry(
    root: &Path,
    manifest: &xtop_layer_api::LayerManifest,
) -> Result<(std::path::PathBuf, bool)> {
    let relative = manifest.entry.as_deref().unwrap_or_default();
    let cargo_toml = root.join("Cargo.toml");
    if cargo_toml.is_file() {
        build_release(root, manifest.runtime)?;
        return Ok((built_entry(root, manifest, relative)?, true));
    }
    Ok((root.join(relative), false))
}

fn build_release(root: &Path, runtime: LayerRuntime) -> Result<()> {
    let mut command = Command::new("cargo");
    command.args(["build", "--release"]);
    if runtime == LayerRuntime::Wasm {
        command.args(["--target", "wasm32-unknown-unknown"]);
    }
    let status = command
        .current_dir(root)
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run cargo: {error}"))?;
    if !status.success() {
        bail!("cargo build --release failed in {}", root.display());
    }
    Ok(())
}
