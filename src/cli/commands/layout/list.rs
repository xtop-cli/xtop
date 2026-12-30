//! `xtop layout list` command.

use crate::bootstrap::load_layout_defs;
use crate::cli::help;
use crate::core::assets::{
    installed_by_name, AssetKind, BASE_AUTHOR, BASE_LAYOUT_NAME, BASE_LICENSE, BASE_VERSION,
};
use crate::core::config;

pub(super) fn list_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYOUT_LIST);
        return Ok(());
    }
    cmd_list();
    Ok(())
}

fn cmd_list() {
    let current = {
        let cfg = config::load_config();
        if cfg.layout_name.is_empty() {
            cfg.layout_mode.label().to_string()
        } else {
            cfg.layout_name
        }
    };
    println!(
        "{:<2} {:<22} {:<12} {:<8} {:<12} LICENSE",
        "", "LAYOUT", "SOURCE", "VERSION", "AUTHOR"
    );
    for def in load_layout_defs() {
        let installed = installed_by_name(AssetKind::Layout, &def.name);
        let base = def.name == BASE_LAYOUT_NAME;
        let source = if base {
            "base"
        } else if installed.is_some() {
            "downloaded"
        } else {
            "user"
        };
        let marker = if def.name == current { "*" } else { "" };
        let version = installed
            .as_ref()
            .map(|a| a.version.as_str())
            .unwrap_or(if base { BASE_VERSION } else { "-" });
        let author = installed
            .as_ref()
            .map(|a| a.author.as_str())
            .unwrap_or(if base { BASE_AUTHOR } else { "-" });
        let license = installed
            .as_ref()
            .map(|a| a.license.as_str())
            .unwrap_or(if base { BASE_LICENSE } else { "-" });
        println!(
            "{:<2} {:<22} {:<12} {:<8} {:<12} {}",
            marker, def.name, source, version, author, license
        );
    }
}
