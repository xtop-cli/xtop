//! Typed runtime-addon groups: `xtop plugin|effect|widget|extension`.
//!
//! Each group owns one [`AddonKind`]: install verifies the manifest kind
//! before staging, list only reads that kind's directory and remove only
//! touches that kind. The generic `xtop addon` group stays unchanged.

use crate::cli::help;
use crate::core::addons;
use crate::core::addons::contract::AddonKind;

use super::addon_actions_label;
use super::install;

pub(crate) fn typed_command(kind: AddonKind, args: &[String]) -> anyhow::Result<()> {
    let name = kind.dir_name();
    let Some(sub) = args.get(2) else {
        help::show(&help::kind_group(name));
        return Ok(());
    };
    match sub.as_str() {
        "-h" | "--help" => {
            help::show(&help::kind_group(name));
            Ok(())
        }
        "install" => {
            if help::wants_help(&args[3..]) {
                help::show(&help::kind_install(name));
                return Ok(());
            }
            let request = install::parse(&args[3..], &help::kind_install(name), true);
            install::run(request, Some(kind))
        }
        "list" => {
            if help::wants_help(&args[3..]) {
                help::show(&help::kind_list(name));
                return Ok(());
            }
            if args.len() > 3 {
                help::usage_error(&help::kind_list(name), "list takes no arguments");
            }
            cmd_list(kind);
            Ok(())
        }
        "remove" => {
            if help::wants_help(&args[3..]) {
                help::show(&help::kind_remove(name));
                return Ok(());
            }
            let Some(id) = args.get(3) else {
                help::usage_error(&help::kind_remove(name), "provide an addon id");
            };
            if args.len() > 4 {
                help::usage_error(&help::kind_remove(name), "only one addon id may be given");
            }
            cmd_remove(kind, id)
        }
        other => help::usage_error(
            &help::kind_group(name),
            &format!("xtop {name}: unknown command '{other}'"),
        ),
    }
}

fn cmd_list(kind: AddonKind) {
    let addons = addons::list(kind);
    if addons.is_empty() {
        println!("No {} addons installed.", kind.dir_name());
        return;
    }
    println!("{}s:", kind.dir_name());
    for addon in addons {
        let actions = addon_actions_label(&addon);
        println!(
            "  {} ({}) v{}{actions}",
            addon.manifest.id, addon.manifest.name, addon.manifest.version
        );
    }
}

fn cmd_remove(kind: AddonKind, id: &str) -> anyhow::Result<()> {
    let removed = addons::remove_kind(kind, id)?;
    println!(
        "Removed {} addon '{}': {}",
        removed.kind.dir_name(),
        id,
        removed.dir.display()
    );
    Ok(())
}
