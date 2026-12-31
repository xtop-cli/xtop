//! Unix update execution: `bash -s -- ...`, elevated with `sudo`.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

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

/// Stream the installer into `bash -s -- ...` (or `sudo bash -s -- ...`).
pub(crate) fn run_installer(
    bytes: &[u8],
    bin_dir: &Path,
    version: Option<&str>,
    yes: bool,
    privileged: bool,
) -> anyhow::Result<()> {
    let installer = installer();
    let mut args: Vec<std::ffi::OsString> = vec![
        "-s".into(),
        "--".into(),
        "--bin-dir".into(),
        bin_dir.as_os_str().to_os_string(),
        "--yes".into(),
    ];
    if let Some(version) = version {
        args.push(installer.version_flag.into());
        args.push(version.into());
    }

    let mut command = elevated_command(installer.program, yes, privileged);
    command.args(&args).stdin(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| anyhow::anyhow!("failed to run bash installer: {error}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| anyhow::anyhow!("failed to open the installer's stdin"))?;
    let write_result = stdin.write_all(bytes).and_then(|_| stdin.flush());
    drop(stdin);
    let status = child
        .wait()
        .map_err(|error| anyhow::anyhow!("failed to wait for bash installer: {error}"))?;
    if !status.success() {
        anyhow::bail!("bash installer exited with {status}");
    }
    write_result.map_err(|error| anyhow::anyhow!("failed to stream installer to bash: {error}"))?;
    Ok(())
}

/// Run a command, wrapping it in `sudo` when elevation is required.
pub(crate) fn run_command(
    program: &str,
    args: &[String],
    yes: bool,
    privileged: bool,
) -> anyhow::Result<()> {
    let mut command = elevated_command(program, yes, privileged);
    command.args(args);
    let status = command
        .status()
        .map_err(|error| anyhow::anyhow!("failed to run {program}: {error}"))?;
    if !status.success() {
        anyhow::bail!("{program} exited with {status}");
    }
    Ok(())
}

fn elevated_command(program: &str, yes: bool, privileged: bool) -> Command {
    if privileged && !is_root() {
        let mut command = Command::new("sudo");
        if yes {
            command.arg("-n");
        }
        command.arg("--").arg(program);
        command
    } else {
        Command::new(program)
    }
}

#[cfg(unix)]
fn is_root() -> bool {
    // SAFETY: geteuid has no preconditions and only reads process credentials.
    unsafe { libc::geteuid() == 0 }
}
