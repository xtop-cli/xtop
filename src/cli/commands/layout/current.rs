//! `xtop layout current` command.

use crate::cli::help;
use crate::core::config;

pub(super) fn current_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYOUT_CURRENT);
        return Ok(());
    }
    cmd_current();
    Ok(())
}

fn cmd_current() {
    let cfg = config::load_config();
    if cfg.layout_name.is_empty() {
        println!("{}", cfg.layout_mode.label());
    } else {
        println!("{}", cfg.layout_name);
    }
}
