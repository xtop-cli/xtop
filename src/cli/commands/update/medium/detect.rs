//! Detecting xpm, pacman and cargo installations.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cli::platform::home_dir;

use super::model::Medium;

fn package_owner(tool: &str, args: &[String]) -> Option<String> {
    let output = Command::new(tool).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let name = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())?
        .to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

pub(super) fn xpm_medium(exe: &Path) -> Option<Medium> {
    let package = package_owner(
        "xpm",
        &[
            "query".into(),
            "--owner".into(),
            exe.display().to_string(),
            "-q".into(),
        ],
    )?;
    Some(Medium::Xpm { package })
}

pub(super) fn pacman_medium(exe: &Path) -> Option<Medium> {
    let package = package_owner("pacman", &["-Qoq".into(), exe.display().to_string()])?;
    Some(Medium::Pacman { package })
}

pub(super) fn cargo_install_detected(exe: &Path) -> bool {
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|home| home.join(".cargo")));
    if cargo_home
        .as_ref()
        .map(|root| exe.starts_with(root.join("bin")))
        .unwrap_or(false)
    {
        return true;
    }
    Command::new("cargo")
        .args(["install", "--list"])
        .output()
        .map(|output| {
            output.status.success()
                && String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .any(|line| line.trim_start().starts_with("xtop v"))
        })
        .unwrap_or(false)
}
