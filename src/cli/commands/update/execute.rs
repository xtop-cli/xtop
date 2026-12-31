//! Execution of an update plan.

use crate::core::assets;

use super::medium::Medium;
use super::options::Options;
use super::plan::{current_bin_dir, Plan};
use super::platform;

pub(super) fn execute(medium: &Medium, plan: &Plan, options: &Options) -> anyhow::Result<()> {
    match medium {
        Medium::Binary => execute_binary(plan, options),
        Medium::Xpm { .. } | Medium::Pacman { .. } | Medium::Cargo => {
            let Some(program) = &plan.program else {
                anyhow::bail!("internal error: missing update program");
            };
            println!("Running: {}", plan.display);
            platform::run_command(program, &plan.args, options.yes, plan.needs_privilege)
        }
    }
}

/// Download the installer and stream it into the platform interpreter's
/// stdin: no temp file is written, so there is no fixed path to race.
fn execute_binary(plan: &Plan, options: &Options) -> anyhow::Result<()> {
    let Some(installer) = &plan.installer else {
        anyhow::bail!("internal error: missing binary installer");
    };
    let bytes = assets::fetch_url(installer.url)?;
    let bin_dir = current_bin_dir();
    println!(
        "Running: {} (streamed to {})",
        plan.display, installer.program
    );
    platform::run_installer(
        &bytes,
        &bin_dir,
        options.version.as_deref(),
        options.yes,
        plan.needs_privilege,
    )
}
