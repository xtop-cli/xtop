//! Environment probes shared by every platform.

use std::env;

/// Desktop environment name from `XDG_CURRENT_DESKTOP`/`DESKTOP_SESSION`.
pub fn desktop_env() -> String {
    env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_default()
}

/// Login shell from `SHELL` (unix) or `ComSpec` (Windows).
pub fn shell() -> String {
    env::var("SHELL")
        .or_else(|_| env::var("ComSpec"))
        .unwrap_or_default()
}
