//! Running package-manager and Cargo updates on Windows.

use std::process::Command;

use super::elevation::ELEVATION_HINT;

/// Package-manager and Cargo updates cannot elevate themselves on Windows.
pub(crate) fn run_command(
    program: &str,
    args: &[String],
    _yes: bool,
    privileged: bool,
) -> anyhow::Result<()> {
    if privileged {
        anyhow::bail!(ELEVATION_HINT);
    }
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run {program}: {error}"))?;
    if !status.success() {
        anyhow::bail!("{program} exited with {status}");
    }
    Ok(())
}
