//! `xtop theme` subcommand dispatch.

use crate::cli::help;
use crate::core::assets;

use super::{available, current, fetch, list, set, show};

/// Handle `xtop theme <sub>`.
pub fn theme_command(args: &[String]) -> anyhow::Result<()> {
    let Some(sub) = args.get(2) else {
        help::show(help::THEME);
        return Ok(());
    };
    match sub.as_str() {
        "-h" | "--help" => {
            help::show(help::THEME);
            Ok(())
        }
        "list" => list::list_command(args),
        "available" => available::available_command(args),
        "current" => current::current_command(args),
        "show" => show::show_command(args),
        "set" => set::set_command(args),
        "download" => fetch::download_command(args),
        "path" => {
            if help::wants_help(&args[3..]) {
                help::show(help::THEME_PATH);
                return Ok(());
            }
            println!("{}", assets::themes_dir().display());
            Ok(())
        }
        other => help::usage_error(
            help::THEME,
            &format!("xtop theme: unknown command '{other}'"),
        ),
    }
}
