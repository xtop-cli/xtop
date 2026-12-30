use sha2::{Digest, Sha256};

use crate::core::assets::catalog::{Asset, AssetKind};
use crate::core::assets::installed;

use super::atomic::write_atomic;
use super::report::Outcome;
use super::source::fetch;

pub(super) fn install(kind: AssetKind, asset: &Asset, force: bool) -> anyhow::Result<Outcome> {
    let dir = kind.dir();
    let dest = dir.join(&asset.file);
    let existed = dest.exists();
    if existed && !force {
        return Ok(Outcome::Skipped);
    }

    let bytes = fetch(&asset.url)?;
    verify_sha256(asset, &bytes)?;
    validate_content(kind, &bytes)?;
    write_atomic(&dest, &bytes)?;
    installed::record(kind, asset)?;
    Ok(if existed {
        Outcome::Updated
    } else {
        Outcome::Installed
    })
}

fn verify_sha256(asset: &Asset, bytes: &[u8]) -> anyhow::Result<()> {
    if asset.sha256.is_empty() {
        return Ok(());
    }
    let actual = format!("{:x}", Sha256::digest(bytes));
    if !actual.eq_ignore_ascii_case(&asset.sha256) {
        anyhow::bail!(
            "asset '{}' checksum mismatch: expected {}, got {}",
            asset.id,
            asset.sha256,
            actual
        );
    }
    Ok(())
}

fn validate_content(kind: AssetKind, bytes: &[u8]) -> anyhow::Result<()> {
    let source = std::str::from_utf8(bytes)
        .map_err(|error| anyhow::anyhow!("asset is not valid UTF-8: {error}"))?;
    match kind {
        AssetKind::Theme => {
            crate::core::theme::parse_theme_source(source)
                .ok_or_else(|| anyhow::anyhow!("downloaded theme is not a valid JSONC theme"))?;
        }
        AssetKind::Layout => {
            crate::core::layout::parse_layout_err(source)
                .map_err(|error| anyhow::anyhow!("downloaded layout is invalid: {error}"))?;
        }
    }
    Ok(())
}
