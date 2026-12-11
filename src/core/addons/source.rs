//! Source addon resolution: local directories and shallow git clones.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::contract::{AddonKind, AddonManifest, AddonProtocol};
use anyhow::{bail, Context, Result};

use super::install::{self, temp_path};

/// Resolve a local path or clone a git URL into a temporary directory.
pub(super) fn root(source: &str) -> Result<(PathBuf, Option<PathBuf>)> {
    let source = source.trim();
    if is_git_url(source) {
        let temp = temp_path("source", &std::env::temp_dir());
        let status = Command::new("git")
            .args(["clone", "--depth", "1", "--"])
            .arg(source)
            .arg(&temp)
            .status()
            .map_err(|error| anyhow::anyhow!("failed to run git: {error}"))?;
        if !status.success() {
            let _ = fs::remove_dir_all(&temp);
            bail!("git clone failed for {source}");
        }
        return Ok((temp.clone(), Some(temp)));
    }
    let path = PathBuf::from(source);
    if !path.is_dir() {
        bail!("source '{}' is not a directory", path.display());
    }
    Ok((path, None))
}

/// Build when needed, resolve the entrypoint and stage the addon.
///
/// `expected_kind` is checked right after the manifest is parsed, before any
/// build or staging, so typed commands cannot install the wrong kind.
pub(super) fn from_source(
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

fn is_git_url(value: &str) -> bool {
    ["http://", "https://", "ssh://", "git://", "git@"]
        .iter()
        .any(|prefix| value.starts_with(prefix))
}

fn build_release(root: &Path) -> Result<()> {
    let status = Command::new("cargo")
        .args(["build", "--release"])
        .current_dir(root)
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run cargo: {error}"))?;
    if !status.success() {
        bail!("cargo build --release failed in {}", root.display());
    }
    Ok(())
}

fn build_wasm_release(root: &Path) -> Result<()> {
    let status = Command::new("cargo")
        .args(["build", "--release", "--target", "wasm32-unknown-unknown"])
        .current_dir(root)
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run cargo: {error}"))?;
    if !status.success() {
        bail!(
            "cargo build --release --target wasm32-unknown-unknown failed in {}",
            root.display()
        );
    }
    Ok(())
}

/// Locate the produced module under `target/wasm32-unknown-unknown/release/`,
/// preferring the manifest entrypoint stem over any other `.wasm` file.
fn wasm_artifact(root: &Path, relative: &str) -> Result<PathBuf> {
    let release = root
        .join("target")
        .join("wasm32-unknown-unknown")
        .join("release");
    let mut artifacts: Vec<PathBuf> = fs::read_dir(&release)
        .with_context(|| format!("failed to read {}", release.display()))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("wasm")
        })
        .collect();
    artifacts.sort();
    if artifacts.is_empty() {
        bail!("no .wasm artifact produced under {}", release.display());
    }
    let stem = Path::new(relative)
        .file_stem()
        .and_then(|stem| stem.to_str());
    if let Some(stem) = stem {
        if let Some(found) = artifacts
            .iter()
            .find(|path| path.file_stem().and_then(|name| name.to_str()) == Some(stem))
        {
            return Ok(found.clone());
        }
    }
    if artifacts.len() > 1 {
        eprintln!(
            "[xtop] several .wasm artifacts under {}; installing {}",
            release.display(),
            artifacts[0].display()
        );
    }
    Ok(artifacts.remove(0))
}

#[cfg(test)]
mod tests {
    use super::wasm_artifact;
    use std::fs;
    use std::path::PathBuf;

    fn temp_root(label: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("xtop-wasm-artifact-{}-{label}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn wasm_artifact_prefers_the_entrypoint_stem() {
        let root = temp_root("stem");
        let release = root.join("target/wasm32-unknown-unknown/release");
        fs::create_dir_all(&release).unwrap();
        fs::write(release.join("other.wasm"), b"other").unwrap();
        fs::write(release.join("clock.wasm"), b"clock").unwrap();

        let found = wasm_artifact(&root, "clock.wasm").unwrap();
        assert_eq!(found.file_name().unwrap(), "clock.wasm");
        let fallback = wasm_artifact(&root, "missing.wasm").unwrap();
        assert_eq!(fallback.file_name().unwrap(), "clock.wasm");

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn wasm_artifact_requires_a_built_module() {
        let root = temp_root("empty");
        fs::create_dir_all(root.join("target/wasm32-unknown-unknown/release")).unwrap();
        let error = wasm_artifact(&root, "widget.wasm").unwrap_err().to_string();
        assert!(error.contains("no .wasm artifact"));
        let _ = fs::remove_dir_all(root);
    }
}
