//! `xtop layout show` command.

use crate::bootstrap::load_layout_defs;
use crate::cli::help;
use crate::core::assets::{installed_by_name, AssetKind, BASE_LAYOUT_NAME};

use super::source::layout_source;

pub(super) fn show_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYOUT_SHOW);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::LAYOUT_SHOW, "Usage: xtop layout show <layout>");
    };
    cmd_show(name)
}

fn cmd_show(name: &str) -> anyhow::Result<()> {
    let defs = load_layout_defs();
    let Some(def) = defs
        .iter()
        .find(|def| def.name == name)
        .or_else(|| defs.iter().find(|def| def.name.eq_ignore_ascii_case(name)))
    else {
        anyhow::bail!("unknown layout '{name}'; install it with 'xtop layout download \"{name}\"'");
    };
    let installed = installed_by_name(AssetKind::Layout, &def.name);
    let source = if def.name == BASE_LAYOUT_NAME {
        "base"
    } else if installed.is_some() {
        "downloaded"
    } else {
        "user"
    };
    println!("name: {}", def.name);
    println!("source: {source}");
    if let Some((path, _)) = layout_source(&def.name) {
        println!("path: {}", path.display());
    }
    if let Some(installed) = installed {
        println!(
            "version: {}  author: {}  license: {}",
            installed.version, installed.author, installed.license
        );
    }
    println!();
    match layout_source(&def.name) {
        Some((_, source)) => print!("{source}"),
        None => println!("(source file not found; using the embedded definition)"),
    }
    Ok(())
}
