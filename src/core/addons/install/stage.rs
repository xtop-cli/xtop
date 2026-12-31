use std::fs;

use anyhow::{bail, Context, Result};

use crate::core::addons::manifest::safe_relative;
use crate::core::addons::{paths, platform};
use xtop_addon_api::{AddonKind, AddonManifest, AddonProtocol};

use super::temp::temp_path;
use super::InstallReport;

/// Reject a manifest whose kind does not match the requested typed install.
pub(crate) fn ensure_kind(
    manifest: &AddonManifest,
    expected_kind: Option<AddonKind>,
) -> Result<()> {
    let Some(expected) = expected_kind else {
        return Ok(());
    };
    if manifest.kind != expected {
        bail!(
            "manifest kind '{}' does not match the requested '{}' install",
            manifest.kind.dir_name(),
            expected.dir_name()
        );
    }
    Ok(())
}

pub(crate) fn stage(
    manifest: &AddonManifest,
    manifest_bytes: &[u8],
    entry_bytes: &[u8],
    relative: &str,
    force: bool,
    expected_kind: Option<AddonKind>,
) -> Result<InstallReport> {
    ensure_kind(manifest, expected_kind)?;
    if !paths::valid_id(&manifest.id) {
        bail!("invalid addon id '{}'", manifest.id);
    }
    let relative = safe_relative(relative)
        .ok_or_else(|| anyhow::anyhow!("entrypoint '{relative}' must be relative"))?;
    let root = paths::root(manifest.kind);
    fs::create_dir_all(&root).with_context(|| format!("failed to create {}", root.display()))?;
    let dest = root.join(&manifest.id);
    if dest.exists() && !force {
        bail!("addon '{}' is already installed; use --force", manifest.id);
    }
    let temp = temp_path(&format!("{}.tmp", manifest.id), &root);
    let staged = fs::create_dir_all(&temp)
        .and_then(|_| fs::write(temp.join("manifest.json"), manifest_bytes))
        .and_then(|_| {
            let entry = temp.join(&relative);
            if let Some(parent) = entry.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&entry, entry_bytes)?;
            if manifest.protocol == AddonProtocol::ProcessJsonV1 {
                platform::ensure_executable(&entry)?;
            }
            Ok(())
        });
    if let Err(error) = staged {
        let _ = fs::remove_dir_all(&temp);
        return Err(anyhow::anyhow!("failed to stage addon: {error}"));
    }
    if dest.exists() {
        fs::remove_dir_all(&dest)
            .with_context(|| format!("failed to replace {}", dest.display()))?;
    }
    if let Err(error) = fs::rename(&temp, &dest) {
        let _ = fs::remove_dir_all(&temp);
        bail!("failed to install addon into {}: {error}", dest.display());
    }
    Ok(InstallReport {
        kind: manifest.kind,
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        dir: dest,
    })
}
