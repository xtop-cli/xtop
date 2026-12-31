use anyhow::{bail, Result};
use sha2::{Digest, Sha256};

use xtop_addon_api::{AddonKind, AddonManifest, AddonProtocol};

use super::stage::{ensure_kind, stage};
use super::InstallReport;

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

fn fetch(source: &str) -> Result<Vec<u8>> {
    crate::core::assets::fetch_url(source)
}
