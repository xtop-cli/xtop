//! `xtop addon inspect` subcommand.

use crate::cli::help;
use crate::core::addons;

pub(super) fn inspect_command(args: &[String]) -> anyhow::Result<()> {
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
