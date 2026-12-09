//! Windows update execution.
//!
//! There is no `sudo` on Windows: elevation is inherited from the terminal.
//! If the target directory is not writable, the updater asks the user to
//! re-run from an elevated shell instead of silently spawning something.
//! The installer is streamed into `powershell -Command -`; it is never
//! written to a temp file.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use super::Installer;

const INSTALLER_URL: &str =
    "https://raw.githubusercontent.com/xtop-cli/xtop/main/install-prebuilt.ps1";

const ELEVATION_HINT: &str =
    "xtop update needs elevated (Administrator) privileges to write to the install directory; \
     run xtop update from an elevated terminal";

pub(crate) fn installer() -> Installer {
    Installer {
        url: INSTALLER_URL,
        program: "powershell",
        version_flag: "-Version",
    }
}

/// Stream a PowerShell envelope into `powershell -NoProfile -Command -`.
pub(crate) fn run_installer(
    bytes: &[u8],
    bin_dir: &Path,
    version: Option<&str>,
    _yes: bool,
    privileged: bool,
) -> anyhow::Result<()> {
    if privileged {
        anyhow::bail!(ELEVATION_HINT);
    }
    let installer = installer();
    let envelope = powershell_envelope(bytes, bin_dir, version, installer.version_flag)?;
    let mut child = Command::new(installer.program)
        .args(["-NoProfile", "-Command", "-"])
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|error| anyhow::anyhow!("failed to run powershell: {error}"))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| anyhow::anyhow!("failed to open the installer's stdin"))?;
    let write_result = stdin
        .write_all(envelope.as_bytes())
        .and_then(|_| stdin.flush());
    drop(stdin);
    let status = child
        .wait()
        .map_err(|error| anyhow::anyhow!("failed to wait for powershell: {error}"))?;
    if !status.success() {
        anyhow::bail!("powershell installer exited with {status}");
    }
    write_result
        .map_err(|error| anyhow::anyhow!("failed to stream installer to powershell: {error}"))?;
    Ok(())
}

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

/// Wrap the installer in a script block so its `param(...)` block can still
/// receive `-BinDir` and `-Version` when PowerShell reads the script from
/// standard input.
fn powershell_envelope(
    bytes: &[u8],
    bin_dir: &Path,
    version: Option<&str>,
    version_flag: &str,
) -> anyhow::Result<String> {
    let script = std::str::from_utf8(bytes)
        .map_err(|error| anyhow::anyhow!("Windows installer is not valid UTF-8: {error}"))?;
    if script.lines().any(|line| line.starts_with("'@")) {
        anyhow::bail!("Windows installer contains a here-string terminator; refusing to stream it");
    }
    let mut invocation = format!(
        "& ([scriptblock]::Create(@'\n{script}\n'@)) -BinDir {}",
        ps_quote(&bin_dir.display().to_string())
    );
    if let Some(version) = version {
        invocation.push_str(&format!(" {version_flag} {}", ps_quote(version)));
    }
    Ok(invocation)
}

fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}
