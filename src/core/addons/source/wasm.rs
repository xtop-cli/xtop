use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

/// Locate the produced module under `target/wasm32-unknown-unknown/release/`,
/// preferring the manifest entrypoint stem over any other `.wasm` file.
pub(super) fn wasm_artifact(root: &Path, relative: &str) -> Result<PathBuf> {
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
