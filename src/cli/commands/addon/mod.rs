//! `xtop addon`: manage catalog assets and installed runtime addons.

use crate::bootstrap::load_layout_defs;
use crate::cli::help;
use crate::core::addons::contract::AddonKind;
use crate::core::addons::{self, paths};
use crate::core::assets::{self, installed_asset, installed_by_name, AssetKind};
use crate::core::theme::load_all_themes;

use super::download;

mod install;
mod typed;

pub(crate) use typed::typed_command;

pub(crate) fn addon_command(args: &[String]) -> anyhow::Result<()> {
    let Some(sub) = args.get(2) else {
        help::show(help::ADDON);
        return Ok(());
    };
    match sub.as_str() {
        "-h" | "--help" => {
            help::show(help::ADDON);
            Ok(())
        }
        "list" => {
            if help::wants_help(&args[3..]) {
                help::show(help::ADDON_LIST);
                return Ok(());
            }
            cmd_list();
            Ok(())
        }
        "available" => {
            if help::wants_help(&args[3..]) {
                help::show(help::ADDON_AVAILABLE);
                return Ok(());
            }
            cmd_available()
        }
        "install" | "download" => {
            let help_text = if sub == "install" {
                help::ADDON_INSTALL
            } else {
                help::ADDON_DOWNLOAD
            };
            if help::wants_help(&args[3..]) {
                help::show(help_text);
                return Ok(());
            }
            if sub == "install" && install::wants_flag_install(&args[3..]) {
                return install::cmd_addon(&args[3..], help_text);
            }
            let request = download::parse(&args[3..], help_text);
            let catalog = assets::fetch_catalog()?;
            let reports = assets::download_config(
                &catalog,
                request.all,
                request.query.as_deref(),
                request.force,
            )?;
            download::print_reports(&reports)
        }
        "execute" | "run" => {
            if help::wants_help(&args[3..]) {
                help::show(help::ADDON_EXECUTE);
                return Ok(());
            }
            let Some(id) = args.get(3) else {
                help::usage_error(help::ADDON_EXECUTE, "provide an addon id");
            };
            let Some(action) = args.get(4) else {
                help::usage_error(help::ADDON_EXECUTE, "provide an action name");
            };
            let params = args.get(5).map(String::as_str).unwrap_or("");
            if args.len() > 6 {
                help::usage_error(help::ADDON_EXECUTE, "too many arguments");
            }
            cmd_execute(id, action, params)
        }
        "inspect" => {
            if help::wants_help(&args[3..]) {
                help::show(help::ADDON_INSPECT);
                return Ok(());
            }
            let Some(id) = args.get(3) else {
                help::usage_error(help::ADDON_INSPECT, "provide an addon id");
            };
            if args.len() > 4 {
                help::usage_error(help::ADDON_INSPECT, "only one addon id may be given");
            }
            cmd_inspect(id)
        }
        "actions" => {
            if help::wants_help(&args[3..]) {
                help::show(help::ADDON_ACTIONS);
                return Ok(());
            }
            let id = args.get(3).map(String::as_str);
            if args.len() > 4 {
                help::usage_error(help::ADDON_ACTIONS, "only one addon id may be given");
            }
            cmd_actions(id)
        }
        "remove" => {
            if help::wants_help(&args[3..]) {
                help::show(help::ADDON_REMOVE);
                return Ok(());
            }
            let Some(id) = args.get(3) else {
                help::usage_error(help::ADDON_REMOVE, "provide an addon id");
            };
            if args.len() > 4 {
                help::usage_error(help::ADDON_REMOVE, "only one addon id may be given");
            }
            cmd_remove(id)
        }
        "path" => {
            if help::wants_help(&args[3..]) {
                help::show(help::ADDON_PATH);
                return Ok(());
            }
            cmd_path(&args[3..])
        }
        other => help::usage_error(
            help::ADDON,
            &format!("xtop addon: unknown command '{other}'"),
        ),
    }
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

pub(super) fn addon_actions_label(addon: &addons::InstalledAddon) -> String {
    let actions = addons::metadata::actions(addon);
    if actions.is_empty() {
        return String::new();
    }
    let names: Vec<&str> = actions.iter().map(|action| action.name.as_str()).collect();
    format!(" [actions: {}]", names.join(", "))
}

fn cmd_inspect(id: &str) -> anyhow::Result<()> {
    let addon = addons::find(id).ok_or_else(|| {
        anyhow::anyhow!("no installed addon with id '{id}' (try `xtop addon list`)")
    })?;
    println!("id: {}", addon.manifest.id);
    println!("name: {}", addon.manifest.name);
    println!("version: {}", addon.manifest.version);
    println!("kind: {}", addon.manifest.kind.dir_name());
    println!("protocol: {}", addon.manifest.protocol.as_str());
    println!("path: {}", addon.dir.display());
    if let Some(description) = addon.manifest.description.as_deref() {
        println!("description: {description}");
    }
    if !addon.manifest.capabilities.is_empty() {
        println!("capabilities: {}", addon.manifest.capabilities.join(", "));
    }
    let actions = addons::metadata::actions(&addon);
    if actions.is_empty() {
        println!("actions: (none declared; use `xtop addon run {id} <action>`)");
    } else {
        println!("actions:");
        for action in actions {
            let suffix = if action.description.is_empty() {
                String::new()
            } else {
                format!(" - {}", action.description)
            };
            println!("  {}{suffix}", action.name);
        }
    }
    if let Some(entrypoint) = addon.entrypoint.as_deref() {
        println!("entrypoint: {}", entrypoint.display());
    }
    Ok(())
}

fn cmd_actions(id: Option<&str>) -> anyhow::Result<()> {
    if let Some(id) = id {
        let addon = addons::find(id).ok_or_else(|| {
            anyhow::anyhow!("no installed addon with id '{id}' (try `xtop addon list`)")
        })?;
        print_actions(&addon);
        return Ok(());
    }
    let mut any = false;
    for kind in paths::EXECUTABLE {
        for addon in addons::list(kind) {
            any = true;
            print_actions(&addon);
        }
    }
    if !any {
        println!("no runtime addons installed (try `xtop addon available`)");
    }
    Ok(())
}

fn print_actions(addon: &addons::InstalledAddon) {
    let actions = addons::metadata::actions(addon);
    println!(
        "{} {} ({})",
        addon.manifest.kind.dir_name(),
        addon.manifest.id,
        addon.manifest.name
    );
    if actions.is_empty() {
        if addon.manifest.kind == AddonKind::Effect {
            println!("  (effect addons do not expose actions)");
        } else {
            println!("  (none declared; custom actions work with `xtop addon run`)");
        }
        return;
    }
    for action in actions {
        let suffix = if action.description.is_empty() {
            String::new()
        } else {
            format!(" - {}", action.description)
        };
        println!("  {}{suffix}", action.name);
    }
}

fn cmd_path(args: &[String]) -> anyhow::Result<()> {
    match args {
        [] => {
            for kind in paths::ALL {
                print_path(kind);
            }
            Ok(())
        }
        [kind] => {
            let Some(kind) = paths::parse_kind(kind) else {
                help::usage_error(help::ADDON_PATH, &format!("unknown addon kind '{kind}'"));
            };
            print_path(kind);
            Ok(())
        }
        _ => help::usage_error(help::ADDON_PATH, "only one addon kind may be given"),
    }
}

fn print_path(kind: AddonKind) {
    match kind {
        AddonKind::Theme => println!("themes: {}", assets::themes_dir().display()),
        AddonKind::Layout => println!("layouts: {}", assets::layouts_dir().display()),
        other => println!("{}s: {}", other.dir_name(), paths::root(other).display()),
    }
}

fn cmd_remove(id: &str) -> anyhow::Result<()> {
    for removed in addons::remove(id)? {
        println!(
            "Removed {} addon '{}': {}",
            removed.kind.dir_name(),
            id,
            removed.dir.display()
        );
    }
    Ok(())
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

fn cmd_execute(id: &str, action: &str, params: &str) -> anyhow::Result<()> {
    if let Some(result) = crate::core::addons::execute_extension(id, action, params) {
        let output = result.map_err(|error| {
            anyhow::anyhow!("extension '{id}' action '{action}' failed: {error}")
        })?;
        println!("{output}");
        return Ok(());
    }
    let cfg_dir = crate::core::config::config_dir();
    let mut state = crate::bootstrap::initialize_state(&cfg_dir)?;
    let output = state
        .with_plugin_manager_mut(|manager, host| manager.execute(host, id, action, params))
        .ok_or_else(|| anyhow::anyhow!("plugin manager not initialized"))?
        .map_err(|error| anyhow::anyhow!("addon '{id}' action '{action}' failed: {error}"))?;
    println!("{output}");
    Ok(())
}
