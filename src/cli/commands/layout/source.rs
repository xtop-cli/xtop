//! Locating the source of an installed layout definition.

use std::fs;

use crate::core::assets::{self, BASE_LAYOUT_NAME};
use crate::core::layout::parse_layout;

pub(super) fn layout_source(name: &str) -> Option<(std::path::PathBuf, String)> {
    let dir = assets::layouts_dir();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let extension = path.extension().and_then(|ext| ext.to_str());
            if !matches!(extension, Some("json") | Some("jsonc")) {
                continue;
            }
            let Ok(source) = fs::read_to_string(&path) else {
                continue;
            };
            if parse_layout(&source)
                .map(|layout| layout.name == name)
                .unwrap_or(false)
            {
                return Some((path, source));
            }
        }
    }
    if name == BASE_LAYOUT_NAME {
        return Some((
            std::path::PathBuf::from("<embedded base>"),
            assets::base_layout_source().to_string(),
        ));
    }
    None
}
