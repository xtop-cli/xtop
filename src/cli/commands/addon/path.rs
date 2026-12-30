//! `xtop addon path` subcommand.

use crate::cli::help;
use crate::core::addons::paths;
use crate::core::assets;
use xtop_addon_api::AddonKind;

pub(super) fn path_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::ADDON_PATH);
        return Ok(());
    }
    cmd_path(&args[3..])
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
