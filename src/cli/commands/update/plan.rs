//! Command planning for `xtop update` (the dry-run surface).

use std::path::{Path, PathBuf};

use super::medium::{current_executable, Medium};
use super::options::Options;
use super::platform::{self, Installer};

const REPO: &str = "https://github.com/xtop-cli/xtop";

pub(super) struct Plan {
    pub(super) program: Option<String>,
    pub(super) args: Vec<String>,
    pub(super) display: String,
    pub(super) installer: Option<Installer>,
    pub(super) needs_privilege: bool,
}

pub(super) fn build_plan(medium: &Medium, options: &Options) -> Plan {
    match medium {
        Medium::Xpm { package } => {
            let mut args = vec!["install".to_string()];
            if options.yes {
                args.push("--no-confirm".into());
            }
            if !options.force {
                args.push("--needed".into());
            }
            args.push(package.clone());
            let display = format!("xpm {}", args.join(" "));
            Plan {
                program: Some("xpm".into()),
                args,
                display,
                installer: None,
                needs_privilege: true,
            }
        }
        Medium::Pacman { package } => {
            let mut args = vec!["-S".to_string()];
            if options.yes {
                args.push("--noconfirm".into());
            }
            if !options.force {
                args.push("--needed".into());
            }
            args.push(package.clone());
            let display = format!("pacman {}", args.join(" "));
            Plan {
                program: Some("pacman".into()),
                args,
                display,
                installer: None,
                needs_privilege: true,
            }
        }
        Medium::Cargo => {
            let mut args = vec![
                "install".to_string(),
                "--git".into(),
                REPO.into(),
                "--locked".into(),
                "--force".into(),
            ];
            if options.all_features {
                args.push("--all-features".into());
            }
            if let Some(version) = &options.version {
                args.push("--tag".into());
                args.push(format!("v{version}"));
            }
            let display = format!("cargo {}", args.join(" "));
            Plan {
                program: Some("cargo".into()),
                args,
                display,
                installer: None,
                needs_privilege: false,
            }
        }
        Medium::Binary => {
            let installer = platform::installer();
            Plan {
                program: None,
                args: Vec::new(),
                display: format!(
                    "download and run {} for {}",
                    installer.url,
                    current_executable().display()
                ),
                installer: Some(installer),
                needs_privilege: !current_bin_dir_writable(),
            }
        }
    }
}

fn current_bin_dir_writable() -> bool {
    let Some(parent) = current_executable().parent().map(Path::to_path_buf) else {
        return false;
    };
    let probe = parent.join(format!(".xtop-update-{}", std::process::id()));
    std::fs::write(&probe, b"ok")
        .and_then(|_| std::fs::remove_file(&probe))
        .is_ok()
}

/// The directory of the running binary, used for binary installs.
pub(super) fn current_bin_dir() -> PathBuf {
    current_executable()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}
