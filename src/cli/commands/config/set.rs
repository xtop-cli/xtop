//! `xtop config set` command.

use crate::cli::help;
use crate::core::config::{self, Config};
use serde_json::Value;

use super::path::set_path;
use super::validate::{validate_layout, validate_theme};

pub(super) fn cmd_set(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::CONFIG_SET);
        return Ok(());
    }
    let Some(path) = args.get(3) else {
        help::usage_error(
            help::CONFIG_SET,
            "Usage: xtop config set <key.path> <value>",
        );
    };
    let Some(raw) = args.get(4) else {
        help::usage_error(
            help::CONFIG_SET,
            "Usage: xtop config set <key.path> <value>",
        );
    };
    if args.len() > 5 {
        help::usage_error(help::CONFIG_SET, "too many arguments");
    }
    let mut value = serde_json::to_value(config::load_config())
        .map_err(|error| anyhow::anyhow!("failed to encode config: {error}"))?;
    set_path(&mut value, path, parse_value(raw))?;
    let config: Config = serde_json::from_value(value)
        .map_err(|error| anyhow::anyhow!("invalid config value for '{path}': {error}"))?;
    if path == "theme" {
        validate_theme(&config.theme)?;
    }
    if path == "layout_name" && !config.layout_name.is_empty() {
        validate_layout(&config.layout_name)?;
    }
    config::save_config(&config)
        .map_err(|error| anyhow::anyhow!("failed to save config: {error}"))?;
    println!("Set {path}.");
    Ok(())
}

fn parse_value(raw: &str) -> Value {
    serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.to_string()))
}
