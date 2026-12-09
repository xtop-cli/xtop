//! Installation-medium detection for `xtop update`.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::cli::platform::home_dir;

use super::options::MethodChoice;

#[derive(Clone, Debug)]
pub(super) enum Medium {
    Xpm { package: String },
    Pacman { package: String },
    Cargo,
    Binary,
}

impl Medium {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Xpm { .. } => "xpm",
            Self::Pacman { .. } => "pacman",
            Self::Cargo => "cargo",
            Self::Binary => "binary",
        }
    }

    pub(super) fn package(&self) -> Option<&str> {
        match self {
            Self::Xpm { package } | Self::Pacman { package } => Some(package),
            Self::Cargo | Self::Binary => None,
        }
    }
}

pub(super) fn resolve_medium(choice: MethodChoice) -> anyhow::Result<Medium> {
    let exe = current_executable();
    match choice {
        MethodChoice::Xpm => xpm_medium(&exe).ok_or_else(|| {
            anyhow::anyhow!(
                "{} is not owned by an xpm package; use --method to select the correct medium",
                exe.display()
            )
        }),
        MethodChoice::Pacman => pacman_medium(&exe).ok_or_else(|| {
            anyhow::anyhow!(
                "{} is not owned by a pacman package; use --method to select the correct medium",
                exe.display()
            )
        }),
        MethodChoice::Cargo => Ok(Medium::Cargo),
        MethodChoice::Binary => Ok(Medium::Binary),
        MethodChoice::Auto => {
            if let Some(medium) = xpm_medium(&exe) {
                return Ok(medium);
            }
            if let Some(medium) = pacman_medium(&exe) {
                return Ok(medium);
            }
            if cargo_install_detected(&exe) {
                return Ok(Medium::Cargo);
            }
            Ok(Medium::Binary)
        }
    }
}

pub(super) fn current_executable() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.canonicalize().ok())
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_else(|| PathBuf::from("xtop"))
}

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

fn xpm_medium(exe: &Path) -> Option<Medium> {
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

fn pacman_medium(exe: &Path) -> Option<Medium> {
    let package = package_owner("pacman", &["-Qoq".into(), exe.display().to_string()])?;
    Some(Medium::Pacman { package })
}

fn cargo_install_detected(exe: &Path) -> bool {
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
