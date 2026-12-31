use std::fs;
use std::path::Path;

use crate::core::layout::model::LayoutDef;

use super::parse::parse_layout;

/// Load every `*.json`/`*.jsonc` layout from a directory.
///
/// Invalid files are skipped (they are reported by name on stderr when
/// debugging is enabled) so a broken user file never kills the app.
pub fn load_layouts_from_dir(dir: &Path) -> Vec<LayoutDef> {
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str());
            if matches!(ext, Some("json") | Some("jsonc")) {
                if let Ok(data) = fs::read_to_string(&path) {
                    match parse_layout(&data) {
                        Some(def) => out.push(def),
                        None => {
                            eprintln!("[xtop] skipping invalid layout file: {}", path.display())
                        }
                    }
                }
            }
        }
    }
    out
}

/// Merge defaults with user layouts: user files override defaults with the
/// same name, and extra user layouts are appended (user wins).
pub fn merge_layouts(defaults: Vec<LayoutDef>, custom: Vec<LayoutDef>) -> Vec<LayoutDef> {
    let mut merged = defaults;
    for user in custom {
        if let Some(slot) = merged.iter_mut().find(|d| d.name == user.name) {
            *slot = user;
        } else {
            merged.push(user);
        }
    }
    merged
}
