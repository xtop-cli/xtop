//! `xtop update` command dispatch.

use serde_json::json;

use crate::cli::help;

use super::check::check_update;
use super::dry_run::print_plan;
use super::execute;
use super::medium::{self, Medium};
use super::options::parse_options;
use super::plan;

pub(crate) fn update_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[2..]) {
        help::show(help::UPDATE);
        return Ok(());
    }
    let options = parse_options(&args[2..])?;
    let medium = medium::resolve_medium(options.method)?;

    if options.all_features && !matches!(medium, Medium::Cargo) {
        anyhow::bail!("--all-features is only valid for a cargo installation");
    }
    if options.version.is_some() && matches!(medium, Medium::Xpm { .. } | Medium::Pacman { .. }) {
        anyhow::bail!("--version is only supported for cargo and standalone binary installs");
    }

    let plan = plan::build_plan(&medium, &options);

    if options.check {
        return check_update(&medium, &plan, options.json);
    }

    if options.dry_run {
        return print_plan(&medium, &plan, options.json);
    }

    execute::execute(&medium, &plan, &options)?;
    if options.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "schema": 1,
                "method": medium.name(),
                "package": medium.package(),
                "command": plan.display,
                "executed": true,
            }))
            .map_err(|error| anyhow::anyhow!("failed to encode JSON: {error}"))?
        );
    } else {
        println!("Update completed through {}.", medium.name());
    }
    Ok(())
}
