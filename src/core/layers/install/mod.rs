//! Layer installation: local/git/catalog source builds and prebuilt binaries.

mod binary;
mod catalog;
mod resolve;
mod source;
mod stage;
mod temp;

use catalog::resolve_catalog_entry;
use source::install_from_source;

pub(crate) use stage::InstallLayerReport;

/// Install flags shared by `xtop layer install` and catalog routing.
#[derive(Clone, Debug, Default)]
pub(crate) struct InstallLayerRequest {
    /// Layer name, local directory or git/URL source.
    pub target: String,
    /// Source repository override (`--repo`): local directory or git URL.
    pub repo: Option<String>,
    /// Expected SHA-256 for a prebuilt binary (`--sha256`).
    pub sha256: Option<String>,
    /// Prebuilt binary URL (`--binary`).
    pub binary: Option<String>,
    /// Manifest path/URL for a prebuilt binary (`--manifest`).
    pub manifest: Option<String>,
    /// Replace an existing layer directory (`--force`).
    pub force: bool,
}

/// Install a layer from any supported source.
pub(crate) fn install_layer(request: &InstallLayerRequest) -> anyhow::Result<InstallLayerReport> {
    if let Some(url) = request.binary.as_deref() {
        if request.sha256.is_none() {
            anyhow::bail!("--sha256 is required with --binary");
        }
        let manifest = request
            .manifest
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("--manifest is required with --binary"))?;
        return binary::install_binary_layer(
            url,
            manifest,
            request.sha256.as_deref(),
            request.force,
        );
    }
    if request.sha256.is_some() {
        anyhow::bail!("--sha256 is only valid with --binary");
    }
    let target = request.target.trim();
    if target.is_empty() {
        anyhow::bail!("layer install needs a name, local path or URL");
    }
    if resolve::is_local_dir(target) {
        let source = resolve::with_optional_name(target, None, request.repo.as_deref())?;
        return install_from_source(&source, request.force);
    }
    if resolve::is_git_url(target) {
        let source = resolve::with_optional_name(target, None, None)?;
        return install_from_source(&source, request.force);
    }
    if let Some(repo) = request.repo.as_deref() {
        let source = resolve::with_optional_name(repo, Some(target), None)?;
        return install_from_source(&source, request.force);
    }
    let resolved = resolve_catalog_entry(target)?;
    let source = resolve::with_optional_name(&resolved.repo, Some(target), Some(&resolved.path))?;
    install_from_source(&source, request.force)
}
