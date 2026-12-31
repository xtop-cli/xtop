//! `xtop config list` command.

use crate::cli::help;
use crate::core::config;

pub(super) fn cmd_list(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::CONFIG_LIST);
        return Ok(());
    }
    let config = serde_json::to_value(config::load_config())
        .map_err(|error| anyhow::anyhow!("failed to encode config: {error}"))?;
    println!(
        "{}",
        serde_json::to_string_pretty(&config)
            .map_err(|error| anyhow::anyhow!("failed to encode config: {error}"))?
    );
    Ok(())
}
