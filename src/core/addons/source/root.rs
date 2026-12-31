use std::fs;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{bail, Result};

use crate::core::addons::install::temp_path;

/// Resolve a local path or clone a git URL into a temporary directory.
pub(crate) fn root(source: &str) -> Result<(PathBuf, Option<PathBuf>)> {
    let source = source.trim();
    if is_git_url(source) {
        let temp = temp_path("source", &std::env::temp_dir());
        let status = Command::new("git")
            .args(["clone", "--depth", "1", "--"])
            .arg(source)
            .arg(&temp)
            .status()
            .map_err(|error| anyhow::anyhow!("failed to run git: {error}"))?;
        if !status.success() {
            let _ = fs::remove_dir_all(&temp);
            bail!("git clone failed for {source}");
        }
        return Ok((temp.clone(), Some(temp)));
    }
    let path = PathBuf::from(source);
    if !path.is_dir() {
        bail!("source '{}' is not a directory", path.display());
    }
    Ok((path, None))
}

fn is_git_url(value: &str) -> bool {
    ["http://", "https://", "ssh://", "git://", "git@"]
        .iter()
        .any(|prefix| value.starts_with(prefix))
}
