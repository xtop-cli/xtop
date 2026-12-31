//! Fallback update execution for platforms without a supported installer.

use std::path::Path;

use super::Installer;

const INSTALLER_URL: &str =
    "https://raw.githubusercontent.com/xtop-cli/xtop/main/install-prebuilt.sh";

pub(crate) fn installer() -> Installer {
    Installer {
        url: INSTALLER_URL,
        program: "bash",
        version_flag: "--version",
    }
}

pub(crate) fn run_installer(
    _bytes: &[u8],
    _bin_dir: &Path,
    _version: Option<&str>,
    _yes: bool,
    _privileged: bool,
) -> anyhow::Result<()> {
    anyhow::bail!("standalone binary updates are not supported on this platform")
}

pub(crate) fn run_command(
    program: &str,
    args: &[String],
    _yes: bool,
    privileged: bool,
) -> anyhow::Result<()> {
    if privileged {
        anyhow::bail!(
            "xtop update needs elevated privileges to run {program}; re-run it from an elevated shell"
        );
    }
    let status = std::process::Command::new(program)
        .args(args)
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run {program}: {error}"))?;
    if !status.success() {
        anyhow::bail!("{program} exited with {status}");
    }
    Ok(())
}
