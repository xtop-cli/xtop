//! `xtop layout available` command.

use crate::cli::help;
use crate::core::assets::{self, installed_by_name, AssetKind};

pub(super) fn available_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYOUT_AVAILABLE);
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
        "{:<20} {:<22} {:<10} {:<8} {:<12} {:<20} INSTALLED",
        "ID", "NAME", "CATEGORY", "VERSION", "AUTHOR", "LICENSE"
    );
    for asset in &catalog.layouts {
        let installed = installed_by_name(AssetKind::Layout, &asset.name).is_some();
        let state = if asset.id == catalog.base.layout {
            "base"
        } else if installed {
            "yes"
        } else {
            "no"
        };
        println!(
            "{:<20} {:<22} {:<10} {:<8} {:<12} {:<20} {}",
            asset.id,
            asset.name,
            asset.category.as_deref().unwrap_or("-"),
            asset.version,
            asset.author,
            asset.license,
            state
        );
    }
    Ok(())
}
