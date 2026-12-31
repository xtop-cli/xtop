//! Global flag handling for the hand-written CLI.

use super::commands;
use super::help;
use crate::core::assets::ensure_default_assets;

/// Handle global flags and unknown options, or return `None` to continue.
pub(super) fn handle(args: &[String]) -> Option<anyhow::Result<()>> {
    match args[1].as_str() {
        "--change-theme" | "--ct" => {
            if help::wants_help(&args[2..]) {
                help::show(help::CHANGE_THEME);
                return Some(Ok(()));
            }
            let Some(name) = args.get(2) else {
                help::usage_error(help::CHANGE_THEME, "Usage: xtop --change-theme <theme>");
            };
            ensure_default_assets();
            Some(commands::theme::set_theme(name))
        }
        "--gen-config" => {
            if help::wants_help(&args[2..]) {
                help::show(help::GEN_CONFIG);
                return Some(Ok(()));
            }
            if args.len() > 2 {
                help::usage_error(help::GEN_CONFIG, "Usage: xtop --gen-config");
            }
            Some(commands::config::generate_base_config())
        }
        "--version" | "-V" => {
            println!("xtop {}", env!("CARGO_PKG_VERSION"));
            Some(Ok(()))
        }
        "--help" | "-h" => {
            help::show(help::GLOBAL);
            Some(Ok(()))
        }
        other if other.starts_with('-') => {
            help::usage_error(help::GLOBAL, &format!("unknown option '{other}'"));
        }
        _ => None,
    }
}
