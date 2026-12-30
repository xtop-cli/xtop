use std::fs;
use std::path::Path;
use std::process::Command;

use crate::core::assets::catalog::Catalog;

pub const DEFAULT_CATALOG_URL: &str =
    "https://raw.githubusercontent.com/xtop-cli/themes/main/catalog.json";

/// Where `xtop config download` looks for the catalog. Override with
/// `XTOP_CATALOG_URL` for local testing or a mirror.
pub fn catalog_url() -> String {
    std::env::var("XTOP_CATALOG_URL").unwrap_or_else(|_| DEFAULT_CATALOG_URL.to_string())
}

/// Fetch and validate the catalog.
pub fn fetch_catalog() -> anyhow::Result<Catalog> {
    let url = catalog_url();
    let bytes = fetch(&url)?;
    Catalog::parse(&bytes)
}

/// Fetch a URL or local file path. Shared with the self-update command.
pub(crate) fn fetch_url(url: &str) -> anyhow::Result<Vec<u8>> {
    fetch(url)
}

pub(super) fn fetch(url: &str) -> anyhow::Result<Vec<u8>> {
    if let Some(path) = url.strip_prefix("file://") {
        return fs::read(path).map_err(|error| anyhow::anyhow!("failed to read {}: {error}", path));
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        return curl(url);
    }
    if Path::new(url).is_file() {
        return fs::read(url).map_err(|error| anyhow::anyhow!("failed to read {url}: {error}"));
    }
    anyhow::bail!("unsupported URL '{url}'")
}

fn curl(url: &str) -> anyhow::Result<Vec<u8>> {
    let output = Command::new("curl")
        .args(["-fsSL", "--max-time", "60", url])
        .output()
        .map_err(|error| {
            anyhow::anyhow!("failed to run curl ({error}); install curl to download assets")
        })?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("curl failed for {url}: {}", message.trim());
    }
    Ok(output.stdout)
}
