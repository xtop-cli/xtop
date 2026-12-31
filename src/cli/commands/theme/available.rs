//! `xtop theme available` command.

use crate::cli::help;
use crate::core::assets::{self, installed_asset, AssetKind, BASE_THEME_NAME};

pub(super) fn available_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::THEME_AVAILABLE);
        return Ok(());
    }
    cmd_available()
}

fn cmd_available() -> anyhow::Result<()> {
    let catalog = assets::fetch_catalog()?;
    println!(
        "Catalog {} ({})",
        catalog.catalog_version, catalog.generated
    );
    println!(
        "{:<12} {:<12} {:<8} {:<12} {:<20} INSTALLED",
        "THEME", "NAME", "VERSION", "AUTHOR", "LICENSE"
    );
    for asset in &catalog.themes {
        let installed = installed_asset(AssetKind::Theme, &asset.id).is_some();
        let state = if asset.id == BASE_THEME_NAME {
            "base"
        } else if installed {
            "yes"
        } else {
            "no"
        };
        println!(
            "{:<12} {:<12} {:<8} {:<12} {:<20} {}",
            asset.id, asset.name, asset.version, asset.author, asset.license, state
        );
    }
    Ok(())
}
