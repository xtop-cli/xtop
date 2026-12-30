//! `xtop config get` command.

use crate::cli::help;
use crate::core::config;

use super::path::get_path;

pub(super) fn cmd_get(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::CONFIG_GET);
        return Ok(());
    }
    let Some(path) = args.get(3) else {
        help::usage_error(help::CONFIG_GET, "Usage: xtop config get <key.path>");
    };
    let config = serde_json::to_value(config::load_config())
        .map_err(|error| anyhow::anyhow!("failed to encode config: {error}"))?;
    let Some(value) = get_path(&config, path) else {
        anyhow::bail!("config key '{path}' does not exist");
    };
    if let Some(text) = value.as_str() {
        println!("{text}");
    } else {
        println!(
            "{}",
            serde_json::to_string_pretty(value)
                .map_err(|error| anyhow::anyhow!("failed to encode value: {error}"))?
        );
    }
    Ok(())
}
