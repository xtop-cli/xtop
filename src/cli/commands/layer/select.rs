use crate::cli::help;
use crate::core::config;
use crate::core::layers;

/// `xtop layer use <name>`.
pub(super) fn use_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYER_USE);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::LAYER_USE, "Usage: xtop layer use <name>");
    };
    if args.len() > 4 {
        help::usage_error(help::LAYER_USE, "too many arguments");
    }
    if !layers::is_system(name) && layers::find(name).is_none() {
        anyhow::bail!("layer '{name}' is not installed (try 'xtop layer list')");
    }
    let layer_name = if layers::is_system(name) {
        layers::SYSTEM_LAYER.to_string()
    } else {
        name.to_string()
    };
    let mut cfg = config::load_config();
    cfg.layer = layer_name.clone();
    config::save_config(&cfg).map_err(|error| anyhow::anyhow!("failed to save config: {error}"))?;
    println!("Active layer set to '{layer_name}'.");
    println!("New xtop sessions use it on the next start.");
    Ok(())
}

/// `xtop layer remove <name>`.
pub(super) fn remove_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYER_REMOVE);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::LAYER_REMOVE, "Usage: xtop layer remove <name>");
    };
    if args.len() > 4 {
        help::usage_error(help::LAYER_REMOVE, "too many arguments");
    }
    if layers::is_system(name) {
        anyhow::bail!("the built-in 'system' layer cannot be removed");
    }
    if !layers::valid_name(name) {
        anyhow::bail!("invalid layer name '{name}'");
    }
    let dir = layers::layer_dir(name);
    if !dir.is_dir() {
        anyhow::bail!("layer '{name}' is not installed");
    }
    std::fs::remove_dir_all(&dir)
        .map_err(|error| anyhow::anyhow!("failed to remove {}: {error}", dir.display()))?;
    let mut cfg = config::load_config();
    if cfg.layer == *name {
        cfg.layer = layers::SYSTEM_LAYER.to_string();
        config::save_config(&cfg)
            .map_err(|error| anyhow::anyhow!("failed to save config: {error}"))?;
        println!("Active layer reset to '{}'.", layers::SYSTEM_LAYER);
    }
    println!("Removed layer '{name}'.");
    Ok(())
}
