//! `xtop update`: update the running installation through the medium that
//! installed it (xpm, pacman, cargo or a standalone release binary).

use serde_json::json;

use crate::cli::help;

mod execute;
mod medium;
mod options;
mod plan;
mod platform;
#[cfg(test)]
mod tests;
mod version;

use medium::Medium;
use options::parse_options;
use plan::Plan;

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

fn check_update(medium: &Medium, plan: &Plan, json_output: bool) -> anyhow::Result<()> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let latest = version::latest_version()?;
    let update_available = latest
        .as_deref()
        .map(|latest| version::is_newer(latest, &current))
        .unwrap_or(false);
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "schema": 1,
                "method": medium.name(),
                "package": medium.package(),
                "installed_version": current,
                "latest_version": latest,
                "update_available": update_available,
                "command": plan.display,
                "executed": false,
            }))
            .map_err(|error| anyhow::anyhow!("failed to encode JSON: {error}"))?
        );
    } else {
        println!("method: {}", medium.name());
        if let Some(package) = medium.package() {
            println!("package: {package}");
        }
        println!("installed: {current}");
        match &latest {
            Some(latest) => println!("latest: {latest}"),
            None => println!("latest: no published release found"),
        }
        if update_available {
            println!("update available");
        } else {
            println!("up to date");
        }
        println!("command: {}", plan.display);
    }
    Ok(())
}

fn print_plan(medium: &Medium, plan: &Plan, json_output: bool) -> anyhow::Result<()> {
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "schema": 1,
                "method": medium.name(),
                "package": medium.package(),
                "command": plan.display,
                "executed": false,
            }))
            .map_err(|error| anyhow::anyhow!("failed to encode JSON: {error}"))?
        );
    } else {
        println!("method: {}", medium.name());
        if let Some(package) = medium.package() {
            println!("package: {package}");
        }
        println!("command: {}", plan.display);
        println!("dry-run: not executed");
    }
    Ok(())
}
