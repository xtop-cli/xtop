//! `xtop info` command.

use crate::cli::help;
use crate::core::assets;
use crate::core::config;

use super::inventory::info_value;
use super::probe::{count_assets, enabled_features, tool_available, yes_no};

pub(crate) fn info_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[2..]) {
        help::show(help::INFO);
        return Ok(());
    }
    let mut json_output = false;
    for arg in &args[2..] {
        match arg.as_str() {
            "--json" => json_output = true,
            other => help::usage_error(help::INFO, &format!("unknown option '{other}'")),
        }
    }
    let value = info_value();
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&value)
                .map_err(|error| anyhow::anyhow!("failed to encode JSON: {error}"))?
        );
    } else {
        println!("xtop {}", env!("CARGO_PKG_VERSION"));
        println!(
            "target: {} {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        );
        let features = enabled_features();
        if features.is_empty() {
            println!("features: none (base build)");
        } else {
            println!("features: {}", features.join(", "));
        }
        println!("config:    {}", config::config_dir().display());
        println!("themes:    {}", assets::themes_dir().display());
        println!("layouts:   {}", assets::layouts_dir().display());
        println!("installed: {}", assets::installed_manifest_path().display());
        println!("catalog:   {}", assets::catalog_url());
        println!(
            "asset files: {} themes, {} layouts",
            count_assets(&assets::themes_dir()),
            count_assets(&assets::layouts_dir())
        );
        println!(
            "tools: curl={} git={} cargo={}",
            yes_no(tool_available("curl")),
            yes_no(tool_available("git")),
            yes_no(tool_available("cargo"))
        );
    }
    Ok(())
}
