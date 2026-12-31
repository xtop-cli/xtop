//! `xtop addon actions` subcommand.

use crate::cli::help;
use crate::core::addons;
use crate::core::addons::paths;
use xtop_addon_api::AddonKind;

pub(super) fn actions_command(args: &[String]) -> anyhow::Result<()> {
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
