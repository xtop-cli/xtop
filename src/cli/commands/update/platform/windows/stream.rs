//! Streaming the Windows installer into PowerShell.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use super::elevation::ELEVATION_HINT;
use super::envelope::powershell_envelope;
use super::installer::installer;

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
