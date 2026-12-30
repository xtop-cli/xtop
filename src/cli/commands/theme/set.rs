//! `xtop theme set` command and theme switching.

use crate::cli::help;
use crate::core::config;

use super::resolve::resolve_theme;

pub(super) fn set_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::THEME_SET);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::THEME_SET, "Usage: xtop theme set <theme>");
    };
    set_theme(name)
}

/// Resolve and persist a theme. Shared with `--change-theme`.
pub fn set_theme(name: &str) -> anyhow::Result<()> {
    let canonical = resolve_theme(name.trim())?;
    let mut cfg = config::load_config();
    cfg.theme = canonical.clone();
    config::save_config(&cfg).map_err(|e| anyhow::anyhow!("failed to save config: {e}"))?;
    println!("Theme set to '{canonical}'.");
    println!("Running xtop instances pick it up on the next tick.");
    Ok(())
}
