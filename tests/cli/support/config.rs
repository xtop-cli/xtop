//! Config-directory isolation for test subprocesses.
//!
//! Unix resolves the config root from `XDG_CONFIG_HOME`; Windows resolves it
//! from `APPDATA`. Setting both keeps every test inside its temporary
//! directory on every platform without touching the real user config.

use std::path::Path;
use std::process::Command;

/// Point the xtop config directory at `dir` on every platform.
pub fn with_config_dir(mut cmd: Command, dir: &Path) -> Command {
    cmd.env("XDG_CONFIG_HOME", dir).env("APPDATA", dir);
    cmd
}
