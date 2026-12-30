//! `xtop config reset` command.

use crate::cli::help;
use crate::core::config::{self, Config};

pub(super) fn cmd_reset(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::CONFIG_RESET);
        return Ok(());
    }
    if !args[3..].iter().any(|arg| arg == "--yes") {
        help::usage_error(help::CONFIG_RESET, "pass --yes to reset config.json");
    }
    let mut config = Config::default();
    if let Some(layout) = crate::bootstrap::load_layout_defs().first() {
        config.layout_name = layout.name.clone();
    }
    config::save_config(&config)
        .map_err(|error| anyhow::anyhow!("failed to save config: {error}"))?;
    println!("Reset {} to defaults.", config::config_path().display());
    Ok(())
}
