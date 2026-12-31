//! Directory and writability helpers for the running binary.

use std::path::{Path, PathBuf};

use super::super::medium::current_executable;

pub(super) fn current_bin_dir_writable() -> bool {
    let Some(parent) = current_executable().parent().map(Path::to_path_buf) else {
        return false;
    };
    let probe = parent.join(format!(".xtop-update-{}", std::process::id()));
    std::fs::write(&probe, b"ok")
        .and_then(|_| std::fs::remove_file(&probe))
        .is_ok()
}

/// The directory of the running binary, used for binary installs.
pub(crate) fn current_bin_dir() -> PathBuf {
    current_executable()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}
