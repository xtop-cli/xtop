use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};

use crate::core::addons::install;
use xtop_addon_api::{AddonKind, AddonManifest, AddonProtocol};

use super::build::{build_release, build_wasm_release};
use super::wasm::wasm_artifact;

/// Build when needed, resolve the entrypoint and stage the addon.
///
/// `expected_kind` is checked right after the manifest is parsed, before any
/// build or staging, so typed commands cannot install the wrong kind.
pub(crate) fn from_source(
    root: &Path,
    force: bool,
    expected_kind: Option<AddonKind>,
) -> Result<install::InstallReport> {
    let manifest_path = root.join("manifest.json");
    let manifest_bytes = fs::read(&manifest_path)
        .with_context(|| format!("failed to read {}", manifest_path.display()))?;
    let manifest: AddonManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| anyhow::anyhow!("invalid manifest: {error}"))?;
    manifest
        .validate()
        .map_err(|error| anyhow::anyhow!(error))?;
    install::ensure_kind(&manifest, expected_kind)?;
    let relative = manifest
        .entrypoint
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("addon '{}' has no entrypoint", manifest.id))?;
    let wasm_widget =
        manifest.kind == AddonKind::Widget && manifest.protocol == AddonProtocol::WasmV1;
    let entry = if root.join("Cargo.toml").is_file() {
        if wasm_widget {
            build_wasm_release(root)?;
            wasm_artifact(root, relative)?
        } else {
            build_release(root)?;
            let direct = root.join(relative);
            if direct.is_file() {
                direct
            } else {
                let name = Path::new(relative)
                    .file_name()
                    .ok_or_else(|| anyhow::anyhow!("invalid entrypoint '{relative}'"))?;
                let built = root.join("target").join("release").join(name);
                if !built.is_file() {
                    bail!("built entrypoint is missing at {}", built.display());
                }
                built
            }
        }
    } else {
        let direct = root.join(relative);
        if !direct.is_file() {
            bail!("entrypoint {} is missing", direct.display());
        }
        direct
    };
    let entry_bytes =
        fs::read(&entry).with_context(|| format!("failed to read {}", entry.display()))?;
    install::stage(
        &manifest,
        &manifest_bytes,
        &entry_bytes,
        relative,
        force,
        expected_kind,
    )
}
