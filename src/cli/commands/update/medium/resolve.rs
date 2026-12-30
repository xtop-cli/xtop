//! Choosing the update medium from the running executable.

use std::path::PathBuf;

use super::super::options::MethodChoice;
use super::detect::{cargo_install_detected, pacman_medium, xpm_medium};
use super::model::Medium;

pub(crate) fn resolve_medium(choice: MethodChoice) -> anyhow::Result<Medium> {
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

pub(crate) fn current_executable() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.canonicalize().ok())
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_else(|| PathBuf::from("xtop"))
}
