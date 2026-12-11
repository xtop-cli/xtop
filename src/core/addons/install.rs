//! Install source and precompiled addons into the config addon roots.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::contract::{AddonKind, AddonManifest, AddonProtocol};
use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};

use crate::core::addons::manifest::safe_relative;
use crate::core::addons::{paths, platform, source};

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

/// Install a local path or git repository as a runtime addon.
///
/// When `expected_kind` is set, the manifest must declare that kind; the
/// check runs before any build or staging so a mismatched source cannot
/// touch the addon roots.
pub(crate) fn install_source(
    source: &str,
    force: bool,
    expected_kind: Option<AddonKind>,
) -> Result<InstallReport> {
    let (root, clone) = source::root(source)?;
    let result = source::from_source(&root, force, expected_kind);
    if let Some(clone) = clone {
        let _ = fs::remove_dir_all(clone);
    }
    result
}

/// Install a precompiled entrypoint plus its manifest.
pub(crate) fn install_binary(
    url: &str,
    sha256: Option<&str>,
    manifest_source: Option<&str>,
    force: bool,
    expected_kind: Option<AddonKind>,
) -> Result<InstallReport> {
    let manifest_source =
        manifest_source.ok_or_else(|| anyhow::anyhow!("--manifest is required with --binary"))?;
    let manifest_bytes = fetch(manifest_source)?;
    let manifest: AddonManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| anyhow::anyhow!("invalid manifest: {error}"))?;
    manifest
        .validate()
        .map_err(|error| anyhow::anyhow!(error))?;
    ensure_kind(&manifest, expected_kind)?;
    match manifest.protocol {
        AddonProtocol::ProcessJsonV1 | AddonProtocol::WasmV1 => {}
        other => bail!(
            "--binary requires a process_json_v1 or wasm_v1 manifest, got {}",
            other.as_str()
        ),
    }
    let relative = manifest
        .entrypoint
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("manifest has no entrypoint"))?;
    let bytes = fetch(url)?;
    if let Some(expected) = sha256 {
        let actual = format!("{:x}", Sha256::digest(&bytes));
        if !actual.eq_ignore_ascii_case(expected.trim()) {
            bail!("sha256 mismatch: expected {expected}, got {actual}");
        }
    }
    stage(
        &manifest,
        &manifest_bytes,
        &bytes,
        relative,
        force,
        expected_kind,
    )
}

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

/// Reject a manifest whose kind does not match the requested typed install.
pub(super) fn ensure_kind(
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

pub(super) fn stage(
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

fn fetch(source: &str) -> Result<Vec<u8>> {
    crate::core::assets::fetch_url(source)
}
pub(super) fn temp_path(label: &str, parent: &Path) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    parent.join(format!(".{label}-{}-{stamp}", std::process::id()))
}
