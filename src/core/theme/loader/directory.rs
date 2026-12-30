use std::fs;
use std::path::Path;

use crate::core::theme::Theme;

use super::embedded::default_theme;
use super::jsonc::parse_theme_source;

fn load_theme_from_file(path: &Path) -> Option<Theme> {
    let data = fs::read_to_string(path).ok()?;
    parse_theme_source(&data)
}

fn load_themes_from_dir(dir: &Path) -> Vec<Theme> {
    if !dir.exists() {
        return vec![];
    }
    let mut themes = vec![];
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str());
            if ext == Some("json") || ext == Some("jsonc") {
                if let Some(theme) = load_theme_from_file(&path) {
                    themes.push(theme);
                }
            }
        }
    }
    themes
}

/// Where user themes live: the platform-aware config dir (same tree as
/// `config.json` and the layouts), joined with `themes`. This keeps macOS
/// (`~/Library/Application Support/xtop/themes`) and Windows
/// (`%APPDATA%\xtop\themes`) consistent with the rest of the app instead of
/// hard-coding the XDG `~/.config` layout.
pub fn themes_dir() -> std::path::PathBuf {
    crate::core::config::config_dir().join("themes")
}

pub fn load_all_themes() -> Vec<Theme> {
    // Defaults first (index 0 = "x", stable palette position), then user
    // files: a user theme reusing a default name overrides it in place
    // (parity with layouts); new names are appended. Every theme is
    // contrast-normalized at load.
    let mut themes = vec![default_theme()];
    crate::core::theme::contrast::normalize(&mut themes[0]);
    for t in load_themes_from_dir(&themes_dir()) {
        if let Some(slot) = themes.iter_mut().find(|existing| existing.name == t.name) {
            *slot = t;
        } else {
            themes.push(t);
        }
    }
    themes
}
