//! Dry-run plan reporting.

use serde_json::json;

use super::medium::Medium;
use super::plan::Plan;

pub(super) fn print_plan(medium: &Medium, plan: &Plan, json_output: bool) -> anyhow::Result<()> {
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
