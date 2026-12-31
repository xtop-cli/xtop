//! `xtop update --check` reporting.

use serde_json::json;

use super::medium::Medium;
use super::plan::Plan;
use super::version;

pub(super) fn check_update(medium: &Medium, plan: &Plan, json_output: bool) -> anyhow::Result<()> {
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
