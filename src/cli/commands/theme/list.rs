//! `xtop theme list` command.

use crate::cli::help;
use crate::core::assets::{
    installed_asset, AssetKind, BASE_AUTHOR, BASE_LICENSE, BASE_THEME_NAME, BASE_VERSION,
};
use crate::core::theme::load_all_themes;

pub(super) fn list_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::THEME_LIST);
        return Ok(());
    }
    cmd_list();
    Ok(())
}

fn cmd_list() {
    println!(
        "{:<12} {:<12} {:<8} {:<12} LICENSE",
        "THEME", "SOURCE", "VERSION", "AUTHOR"
    );
    for theme in load_all_themes() {
        let installed = installed_asset(AssetKind::Theme, &theme.name);
        let source = if theme.name == BASE_THEME_NAME {
            "base"
        } else if installed.is_some() {
            "downloaded"
        } else {
            "user"
        };
        let version = installed.as_ref().map(|a| a.version.as_str()).unwrap_or(
            if theme.name == BASE_THEME_NAME {
                BASE_VERSION
            } else {
                "-"
            },
        );
        let author = installed.as_ref().map(|a| a.author.as_str()).unwrap_or(
            if theme.name == BASE_THEME_NAME {
                BASE_AUTHOR
            } else {
                "-"
            },
        );
        let license = installed.as_ref().map(|a| a.license.as_str()).unwrap_or(
            if theme.name == BASE_THEME_NAME {
                BASE_LICENSE
            } else {
                "-"
            },
        );
        println!(
            "{:<12} {:<12} {:<8} {:<12} {}",
            theme.name, source, version, author, license
        );
    }
}
