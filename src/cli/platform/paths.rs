//! Path helpers shared by CLI commands.
//!
//! Windows installs are routinely driven from PowerShell, where `HOME` may
//! be set by Git Bash while `USERPROFILE` is the native variable. The home
//! lookup accepts both so update detection works from either shell.

use std::path::PathBuf;

/// The user's home directory, preferring the platform-native variable.
pub(crate) fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
    }
}
