//! `xtop layout check` command.

use std::fs;
use std::path::Path;

use crate::cli::help;
use crate::core::layout::parse_layout_err;

pub(super) fn check_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[3..]) {
        help::show(help::LAYOUT_CHECK);
        return Ok(());
    }
    let Some(path) = args.get(3) else {
        help::usage_error(
            help::LAYOUT_CHECK,
            "Usage: xtop layout check <file.jsonc|file.json>",
        );
    };
    cmd_check(Path::new(path))
}

/// Validate a layout file against the schema.
fn cmd_check(path: &Path) -> anyhow::Result<()> {
    let data = fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("cannot read {}: {e}", path.display()))?;
    match parse_layout_err(&data) {
        Ok(def) => {
            println!("OK  {} -> layout \"{}\" is valid", path.display(), def.name);
            Ok(())
        }
        Err(e) => anyhow::bail!("INVALID {} -> {e}", path.display()),
    }
}
