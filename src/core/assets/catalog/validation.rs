use std::path::Path;

use super::model::{Asset, AssetKind};

pub(super) fn validate_asset(kind: AssetKind, asset: &Asset) -> anyhow::Result<()> {
    if asset.id.trim().is_empty() {
        anyhow::bail!("{} entry has an empty id", kind.as_str());
    }
    if asset.name.trim().is_empty() {
        anyhow::bail!("{} '{}' has an empty name", kind.as_str(), asset.id);
    }
    for (label, value) in [
        ("version", &asset.version),
        ("author", &asset.author),
        ("license", &asset.license),
        ("url", &asset.url),
    ] {
        if value.trim().is_empty() {
            anyhow::bail!("{} '{}' has an empty {label}", kind.as_str(), asset.id);
        }
    }
    validate_file_name(kind, asset)?;
    if !asset.sha256.is_empty()
        && (asset.sha256.len() != 64 || !asset.sha256.chars().all(|c| c.is_ascii_hexdigit()))
    {
        anyhow::bail!("{} '{}' has an invalid sha256", kind.as_str(), asset.id);
    }
    Ok(())
}

fn validate_file_name(kind: AssetKind, asset: &Asset) -> anyhow::Result<()> {
    let path = Path::new(&asset.file);
    if path.file_name().and_then(|name| name.to_str()) != Some(asset.file.as_str()) {
        anyhow::bail!(
            "{} '{}' has an unsafe file name '{}'",
            kind.as_str(),
            asset.id,
            asset.file
        );
    }
    let extension = path.extension().and_then(|ext| ext.to_str());
    if !matches!(extension, Some("json") | Some("jsonc")) {
        anyhow::bail!(
            "{} '{}' must point to a .json or .jsonc file",
            kind.as_str(),
            asset.id
        );
    }
    Ok(())
}
