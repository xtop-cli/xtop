//! Config-directory isolation for test subprocesses.
//!
//! Linux resolves the config root from `XDG_CONFIG_HOME`, Windows from
//! `APPDATA`, and macOS from `$HOME/Library/Application Support`. Setting all
//! of these keeps every test inside its temporary directory on every platform
//! without touching the real user config.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Point the xtop config directory at `dir` on every platform.
pub fn with_config_dir(mut cmd: Command, dir: &Path) -> Command {
    cmd.env("XDG_CONFIG_HOME", dir)
        .env("APPDATA", dir)
        .env("HOME", dir)
        .env("USERPROFILE", dir);
    cmd
}

/// Platform-specific xtop config directory created under [`with_config_dir`].
pub fn config_root(dir: &Path) -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        dir.join("Library").join("Application Support").join("xtop")
    }
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        dir.join("xtop")
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        dir.join(".config").join("xtop")
    }
}
