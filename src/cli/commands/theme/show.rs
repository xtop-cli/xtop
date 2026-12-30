//! `xtop theme show` command.

use crate::cli::help;
use crate::core::assets::{self, installed_asset, AssetKind, BASE_THEME_NAME};
use crate::core::theme::load_all_themes;

pub(super) fn show_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::THEME_SHOW);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::THEME_SHOW, "Usage: xtop theme show <theme>");
    };
    cmd_show(name)
}

fn cmd_show(name: &str) -> anyhow::Result<()> {
    let themes = load_all_themes();
    let Some(theme) = themes.iter().find(|theme| theme.name == name) else {
        anyhow::bail!("unknown theme '{name}'; install it with 'xtop theme download {name}'");
    };
    let installed = installed_asset(AssetKind::Theme, &theme.name);
    let source = if theme.name == BASE_THEME_NAME {
        "base"
    } else if installed.is_some() {
        "downloaded"
    } else {
        "user"
    };
    println!("name: {}", theme.name);
    println!("source: {source}");
    let path = theme_file(&theme.name);
    if let Some(path) = &path {
        println!("path: {}", path.display());
    }
    if let Some(installed) = installed {
        println!(
            "version: {}  author: {}  license: {}",
            installed.version, installed.author, installed.license
        );
    }
    println!();
    println!(
        "{}",
        serde_json::to_string_pretty(theme)
            .map_err(|error| anyhow::anyhow!("failed to encode theme: {error}"))?
    );
    Ok(())
}

fn theme_file(name: &str) -> Option<std::path::PathBuf> {
    let dir = assets::themes_dir();
    for extension in ["jsonc", "json"] {
        let path = dir.join(format!("{name}.{extension}"));
        if path.is_file() {
            return Some(path);
        }
    }
    None
}
