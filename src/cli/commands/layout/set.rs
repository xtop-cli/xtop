//! `xtop layout set` command.

use crate::bootstrap::load_layout_defs;
use crate::cli::help;
use crate::core::config;
use crate::core::layout::layout_mode_for_name;

pub(super) fn set_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYOUT_SET);
        return Ok(());
    }
    let Some(name) = args.get(3) else {
        help::usage_error(help::LAYOUT_SET, "Usage: xtop layout set <layout>");
    };
    set_layout(name)
}

fn set_layout(name: &str) -> anyhow::Result<()> {
    let defs = load_layout_defs();
    let needle = name.trim();
    let exact = defs.iter().find(|def| def.name == needle);
    let case_insensitive = || {
        defs.iter()
            .find(|def| def.name.eq_ignore_ascii_case(needle))
    };
    let Some(def) = exact.or_else(case_insensitive) else {
        let mut available: Vec<&str> = defs.iter().map(|def| def.name.as_str()).collect();
        available.sort_unstable();
        anyhow::bail!(
            "unknown layout '{name}'\navailable layouts: {}\nRun 'xtop layout download {name}' to install it from the catalog.",
            available.join(", ")
        );
    };

    let mut cfg = config::load_config();
    cfg.layout_name = def.name.clone();
    cfg.layout_mode = layout_mode_for_name(&def.name, cfg.layout_mode);
    config::save_config(&cfg).map_err(|e| anyhow::anyhow!("failed to save config: {e}"))?;
    println!("Layout set to '{}'.", def.name);
    println!("Running xtop instances pick it up on the next tick.");
    Ok(())
}
