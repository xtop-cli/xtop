//! `xtop layout` subcommand dispatch.

use crate::cli::help;
use crate::core::assets;

use super::{available, catalog, check, current, list, set, show};

/// Handle `xtop layout <sub>`.
pub fn layout_command(args: &[String]) -> anyhow::Result<()> {
    let Some(sub) = args.get(2) else {
        help::show(help::LAYOUT);
        return Ok(());
    };
    match sub.as_str() {
        "-h" | "--help" => {
            help::show(help::LAYOUT);
            Ok(())
        }
        "list" => list::list_command(args),
        "available" => available::available_command(args),
        "current" => current::current_command(args),
        "show" => show::show_command(args),
        "set" => set::set_command(args),
        "download" | "install" => {
            let help_text = if sub == "install" {
                help::LAYOUT_INSTALL
            } else {
                help::LAYOUT_DOWNLOAD
            };
            catalog::download_command(args, help_text)
        }
        "check" => check::check_command(args),
        "path" => {
            if help::wants_help(&args[3..]) {
                help::show(help::LAYOUT_PATH);
                return Ok(());
            }
            println!("{}", assets::layouts_dir().display());
            Ok(())
        }
        other => help::usage_error(
            help::LAYOUT,
            &format!("xtop layout: unknown command '{other}'"),
        ),
    }
}
