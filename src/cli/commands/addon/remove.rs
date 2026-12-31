//! `xtop addon remove` subcommand.

use crate::cli::help;
use crate::core::addons;

pub(super) fn remove_command(args: &[String]) -> anyhow::Result<()> {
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
