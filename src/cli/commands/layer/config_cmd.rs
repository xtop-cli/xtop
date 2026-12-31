use serde_json::Value;

use crate::cli::help;
use crate::core::layers;

/// `xtop layer config <layer> [get|set|reset] ...`.
pub(super) fn config_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYER_CONFIG);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(
            help::LAYER_CONFIG,
            "Usage: xtop layer config <layer> [get|set|reset]",
        );
    };
    if layers::is_system(name) {
        anyhow::bail!("built-in 'system' has no layer config; use 'xtop config'");
    }
    let Some(layer) = layers::find(name) else {
        anyhow::bail!("layer '{name}' is not installed (try 'xtop layer list')");
    };
    match args.get(4).map(String::as_str) {
        None | Some("show") => {
            let config = layers::load_config(&layer);
            println!("{}", serde_json::to_string_pretty(&config)?);
        }
        Some("get") => {
            let Some(key) = args.get(5) else {
                help::usage_error(
                    help::LAYER_CONFIG,
                    "Usage: xtop layer config <layer> get <key>",
                );
            };
            if args.len() > 6 {
                help::usage_error(help::LAYER_CONFIG, "too many arguments");
            }
            let config = layers::load_config(&layer);
            let value = get_path(&config, key)
                .ok_or_else(|| anyhow::anyhow!("config key '{key}' is not set"))?;
            println!("{}", serde_json::to_string_pretty(value)?);
        }
        Some("set") => {
            let Some(key) = args.get(5) else {
                help::usage_error(
                    help::LAYER_CONFIG,
                    "Usage: xtop layer config <layer> set <key> <value>",
                );
            };
            let Some(raw) = args.get(6) else {
                help::usage_error(
                    help::LAYER_CONFIG,
                    "Usage: xtop layer config <layer> set <key> <value>",
                );
            };
            if args.len() > 7 {
                help::usage_error(help::LAYER_CONFIG, "too many arguments");
            }
            let value = serde_json::from_str(raw).unwrap_or_else(|_| Value::String(raw.clone()));
            layers::set_config_value(&layer, key, value).map_err(anyhow::Error::msg)?;
            println!("Set {key} for layer '{name}'.");
        }
        Some("reset") => {
            if args.len() > 5 {
                help::usage_error(help::LAYER_CONFIG, "too many arguments");
            }
            layers::reset_config(&layer).map_err(anyhow::Error::msg)?;
            println!("Reset config for layer '{name}'.");
        }
        Some(other) => {
            help::usage_error(
                help::LAYER_CONFIG,
                &format!("unknown config action '{other}'"),
            );
        }
    }
    Ok(())
}

fn get_path<'a>(config: &'a Value, key: &str) -> Option<&'a Value> {
    let mut current = config;
    for part in key.split('.').filter(|part| !part.is_empty()) {
        current = current.as_object()?.get(part)?;
    }
    Some(current)
}
