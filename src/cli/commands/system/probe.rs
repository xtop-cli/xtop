//! Environment probes shared by `xtop info` and `xtop doctor`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::cli::platform;

pub(super) fn enabled_features() -> Vec<&'static str> {
    Vec::new()
}

pub(super) fn tool_available(tool: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    let names = [tool.to_string(), format!("{tool}.exe")];
    std::env::split_paths(&path).any(|dir| {
        names.iter().any(|name| {
            let candidate: PathBuf = dir.join(name);
            fs::metadata(&candidate)
                .map(|metadata| platform::is_executable(&metadata))
                .unwrap_or(false)
        })
    })
}

pub(super) fn count_assets(dir: &Path) -> usize {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| {
                    entry
                        .path()
                        .extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| matches!(ext, "json" | "jsonc"))
                })
                .count()
        })
        .unwrap_or(0)
}

pub(super) fn yes_no(value: bool) -> &'static str {
    if value {
        "yes"
    } else {
        "no"
    }
}
