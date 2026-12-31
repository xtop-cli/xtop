//! Building the update command plan for each medium.

use super::super::medium::{current_executable, Medium};
use super::super::options::Options;
use super::super::platform;
use super::model::Plan;
use super::path::current_bin_dir_writable;

const REPO: &str = "https://github.com/xtop-cli/xtop";

pub(crate) fn build_plan(medium: &Medium, options: &Options) -> Plan {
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
