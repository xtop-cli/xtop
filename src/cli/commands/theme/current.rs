//! `xtop theme current` command.

use crate::cli::help;
use crate::core::config;

pub(super) fn current_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::THEME_CURRENT);
        return Ok(());
    }
    println!("{}", config::load_config().theme);
    Ok(())
}
