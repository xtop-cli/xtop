use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use xtop_layer_api::{LayerManifest, LayerRuntime};

use crate::core::assets::fetch_url;

use super::stage::stage_layer;

/// Install a prebuilt layer binary plus its manifest URL/local path.
pub(crate) fn install_binary_layer(
    binary_url: &str,
    manifest_source: &str,
    sha256: Option<&str>,
    force: bool,
) -> Result<super::stage::InstallLayerReport> {
    let manifest_bytes = fetch_url(manifest_source)?;
    let manifest: LayerManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| anyhow::anyhow!("invalid manifest: {error}"))?;
    manifest
        .validate()
        .map_err(|error| anyhow::anyhow!(error))?;
    let expected = sha256.ok_or_else(|| anyhow::anyhow!("--sha256 is required with --binary"))?;
    let bytes = fetch_url(binary_url)?;
    let actual = format!("{:x}", Sha256::digest(&bytes));
    if !actual.eq_ignore_ascii_case(expected.trim()) {
        bail!("sha256 mismatch: expected {expected}, got {actual}");
    }
    stage_layer(&manifest, &manifest_bytes, &bytes, force)
}

/// Locate a built artifact in `root/target/release` (or wasm target).
pub(super) fn built_entry(
    root: &Path,
    manifest: &LayerManifest,
    relative: &str,
) -> Result<std::path::PathBuf> {
    let file_name = Path::new(relative)
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("invalid entry '{relative}'"))?;
    let built = match manifest.runtime {
        LayerRuntime::Native => root.join("target").join("release").join(file_name),
        LayerRuntime::Wasm => root
            .join("target")
            .join("wasm32-unknown-unknown")
            .join("release")
            .join(file_name),
    };
    if built.is_file() {
        return Ok(built);
    }
    bail!(
        "built entry is missing at {}; run the layer build first",
        built.display()
    )
}

pub(super) fn read_manifest_file(root: &Path) -> Result<(LayerManifest, Vec<u8>)> {
    let path = root.join("xtop-layer.json");
    let bytes = fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
    let manifest: LayerManifest = serde_json::from_slice(&bytes)
        .map_err(|error| anyhow::anyhow!("invalid manifest: {error}"))?;
    manifest
        .validate()
        .map_err(|error| anyhow::anyhow!(error))?;
    Ok((manifest, bytes))
}
