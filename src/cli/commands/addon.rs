//! `xtop addon`: manage catalog assets and installed runtime addons.

use crate::bootstrap::load_layout_defs;
use crate::cli::help;
use crate::core::addons::{self, paths};
use crate::core::assets::{self, installed_asset, installed_by_name, AssetKind};
use crate::core::theme::load_all_themes;
use xtop_addon_api::AddonKind;

use super::download;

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
            if sub == "install" && wants_addon_install(&args[3..]) {
                return cmd_install_addon(&args[3..], help_text);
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
        "execute" => {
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

enum AddonInstall {
    Source {
        source: String,
        force: bool,
    },
    Binary {
        url: String,
        sha256: Option<String>,
        manifest: String,
        force: bool,
    },
}

fn wants_addon_install(args: &[String]) -> bool {
    args.iter().any(|arg| {
        matches!(
            arg.as_str(),
            "--source" | "--binary" | "--sha256" | "--manifest"
        )
    })
}

fn parse_addon_install(args: &[String], help_text: &str) -> AddonInstall {
    let mut source = None;
    let mut binary = None;
    let mut sha256 = None;
    let mut manifest = None;
    let mut force = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--force" => force = true,
            "--source" => source = Some(value(&mut iter, help_text, "--source").to_string()),
            "--binary" => binary = Some(value(&mut iter, help_text, "--binary").to_string()),
            "--sha256" => sha256 = Some(value(&mut iter, help_text, "--sha256").to_string()),
            "--manifest" => manifest = Some(value(&mut iter, help_text, "--manifest").to_string()),
            other => help::usage_error(help_text, &format!("unknown option '{other}'")),
        }
    }
    match (source, binary) {
        (Some(source), None) => {
            if sha256.is_some() || manifest.is_some() {
                help::usage_error(help_text, "--sha256 and --manifest require --binary");
            }
            AddonInstall::Source { source, force }
        }
        (None, Some(url)) => {
            let Some(manifest) = manifest else {
                help::usage_error(help_text, "--manifest is required with --binary");
            };
            AddonInstall::Binary {
                url,
                sha256,
                manifest,
                force,
            }
        }
        (Some(_), Some(_)) => help::usage_error(help_text, "choose either --source or --binary"),
        (None, None) => help::usage_error(help_text, "provide --source or --binary"),
    }
}

fn value<'a>(iter: &mut std::slice::Iter<'a, String>, help_text: &str, flag: &str) -> &'a str {
    iter.next()
        .map(String::as_str)
        .unwrap_or_else(|| help::usage_error(help_text, &format!("{flag} needs a value")))
}

fn cmd_install_addon(args: &[String], help_text: &str) -> anyhow::Result<()> {
    let report = match parse_addon_install(args, help_text) {
        AddonInstall::Source { source, force } => addons::install_source(&source, force)?,
        AddonInstall::Binary {
            url,
            sha256,
            manifest,
            force,
        } => addons::install_binary(&url, sha256.as_deref(), Some(&manifest), force)?,
    };
    println!(
        "Installed {} addon '{}' ({}) into {}",
        report.kind.dir_name(),
        report.id,
        report.name,
        report.dir.display()
    );
    Ok(())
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
            println!(
                "  {} ({}) v{}",
                addon.manifest.id, addon.manifest.name, addon.manifest.version
            );
        }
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
    let cfg_dir = crate::core::config::config_dir();
    let mut state = crate::bootstrap::initialize_state(&cfg_dir)?;
    let output = state
        .with_plugin_manager_mut(|manager, host| manager.execute(host, id, action, params))
        .ok_or_else(|| anyhow::anyhow!("plugin manager not initialized"))?
        .map_err(|error| anyhow::anyhow!("addon '{id}' action '{action}' failed: {error}"))?;
    println!("{output}");
    Ok(())
}
