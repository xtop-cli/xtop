use crate::core::assets::catalog::{Asset, AssetKind, Catalog};

use super::install::install;
use super::report::{Outcome, Report};

/// Download all assets of one kind.
pub fn download_kind(
    catalog: &Catalog,
    kind: AssetKind,
    all: bool,
    query: Option<&str>,
    force: bool,
) -> anyhow::Result<Vec<Report>> {
    if all {
        return Ok(download_assets(kind, catalog.assets(kind), force));
    }
    let Some(query) = query else {
        anyhow::bail!("provide an asset name or --all");
    };
    let matches: Vec<&Asset> = catalog
        .assets(kind)
        .iter()
        .filter(|asset| {
            asset.id.eq_ignore_ascii_case(query) || asset.name.eq_ignore_ascii_case(query)
        })
        .collect();
    match matches.as_slice() {
        [] => anyhow::bail!(
            "no {} named '{}' in the catalog; run 'xtop {} available'",
            kind.as_str(),
            query,
            kind.as_str()
        ),
        [asset] => Ok(vec![download_one(kind, asset, force)]),
        _ => anyhow::bail!(
            "ambiguous {} name '{}'; use the catalog id",
            kind.as_str(),
            query
        ),
    }
}

/// Download a theme or layout by name from the shared catalog.
pub fn download_config(
    catalog: &Catalog,
    all: bool,
    query: Option<&str>,
    force: bool,
) -> anyhow::Result<Vec<Report>> {
    if all {
        let mut reports = download_assets(AssetKind::Theme, &catalog.themes, force);
        reports.extend(download_assets(AssetKind::Layout, &catalog.layouts, force));
        return Ok(reports);
    }
    let Some(query) = query else {
        anyhow::bail!("provide an asset name or --all");
    };
    let matches = catalog.find_matches(query);
    if matches.is_empty() {
        anyhow::bail!("no theme or layout named '{query}' in the catalog");
    }
    Ok(matches
        .into_iter()
        .map(|(kind, asset)| download_one(kind, asset, force))
        .collect())
}

fn download_assets(kind: AssetKind, assets: &[Asset], force: bool) -> Vec<Report> {
    assets
        .iter()
        .map(|asset| download_one(kind, asset, force))
        .collect()
}

fn download_one(kind: AssetKind, asset: &Asset, force: bool) -> Report {
    let outcome = match install(kind, asset, force) {
        Ok(outcome) => outcome,
        Err(error) => Outcome::Failed(error.to_string()),
    };
    Report {
        kind,
        id: asset.id.clone(),
        name: asset.name.clone(),
        outcome,
    }
}
