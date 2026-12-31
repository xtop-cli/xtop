use std::path::Path;
use std::process::Command;

use anyhow::{bail, Result};

pub(super) fn build_release(root: &Path) -> Result<()> {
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

pub(super) fn build_wasm_release(root: &Path) -> Result<()> {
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
