//! PowerShell stdin envelope construction.

use std::path::Path;

/// Wrap the installer in a script block so its `param(...)` block can still
/// receive `-BinDir` and `-Version` when PowerShell reads the script from
/// standard input.
pub(super) fn powershell_envelope(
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
