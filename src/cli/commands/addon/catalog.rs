//! `xtop addon list` and `xtop addon available` output.

use crate::bootstrap::load_layout_defs;
use crate::cli::help;
use crate::core::addons::{self, paths};
use crate::core::assets::{self, installed_asset, installed_by_name, AssetKind};
use crate::core::theme::load_all_themes;

use super::label::addon_actions_label;

pub(super) fn list_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::ADDON_LIST);
        return Ok(());
    }
    cmd_list();
    Ok(())
}

pub(super) fn available_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::ADDON_AVAILABLE);
        return Ok(());
    }
    cmd_available()
}

fn cmd_list() {
    println!("themes:");
    for theme in load_all_themes() {
        let source = if installed_asset(AssetKind::Theme, &theme.name).is_some() {
            "downloaded"
        } else {
            "local"
        };
        println!("  {} ({source})", theme.name);
    }
    println!("layouts:");
    for layout in load_layout_defs() {
        let source = if installed_by_name(AssetKind::Layout, &layout.name).is_some() {
            "downloaded"
        } else {
            "local"
        };
        println!("  {} ({source})", layout.name);
    }
    for kind in paths::EXECUTABLE {
        println!("{}s:", kind.dir_name());
        for addon in addons::list(kind) {
            let actions = addon_actions_label(&addon);
            println!(
                "  {} ({}) v{}{actions}",
                addon.manifest.id, addon.manifest.name, addon.manifest.version
            );
        }
    }
}

fn cmd_available() -> anyhow::Result<()> {
    let catalog = assets::fetch_catalog()?;
    println!(
        "Catalog {} ({})",
        catalog.catalog_version, catalog.generated
    );
    println!("themes:");
    for asset in &catalog.themes {
        let state = if installed_asset(AssetKind::Theme, &asset.id).is_some() || asset.base {
            "installed"
        } else {
            "available"
        };
        println!(
            "  {} ({}) v{} {} {} [{}]",
            asset.name, asset.id, asset.version, asset.author, asset.license, state
        );
    }
    println!("layouts:");
    for asset in &catalog.layouts {
        let state = if installed_by_name(AssetKind::Layout, &asset.name).is_some() || asset.base {
            "installed"
        } else {
            "available"
        };
        println!(
            "  {} ({}) v{} {} {} [{}]",
            asset.name, asset.id, asset.version, asset.author, asset.license, state
        );
    }
    Ok(())
}
