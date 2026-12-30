use crate::core::assets::catalog::{Asset, AssetKind};

use super::storage::save;
use super::{load, InstalledAsset, MANIFEST_SCHEMA};

/// Record a downloaded asset in the manifest.
pub fn record(kind: AssetKind, asset: &Asset) -> anyhow::Result<()> {
    let mut manifest = load();
    manifest.schema = MANIFEST_SCHEMA;
    let installed = InstalledAsset {
        name: asset.name.clone(),
        version: asset.version.clone(),
        author: asset.author.clone(),
        license: asset.license.clone(),
        file: asset.file.clone(),
        sha256: asset.sha256.clone(),
    };
    match kind {
        AssetKind::Theme => {
            manifest.themes.insert(asset.id.clone(), installed);
        }
        AssetKind::Layout => {
            manifest.layouts.insert(asset.id.clone(), installed);
        }
    }
    save(&manifest)
}

/// Installed metadata for one asset, if recorded.
pub fn get(kind: AssetKind, id: &str) -> Option<InstalledAsset> {
    let manifest = load();
    match kind {
        AssetKind::Theme => manifest.themes.get(id).cloned(),
        AssetKind::Layout => manifest.layouts.get(id).cloned(),
    }
}

/// Find installed metadata by display name.
pub fn find_by_name(kind: AssetKind, name: &str) -> Option<InstalledAsset> {
    let manifest = load();
    let assets = match kind {
        AssetKind::Theme => &manifest.themes,
        AssetKind::Layout => &manifest.layouts,
    };
    assets
        .values()
        .find(|asset| asset.name.eq_ignore_ascii_case(name))
        .cloned()
}
