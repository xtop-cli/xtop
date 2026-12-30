//! Effective layout definition loading.

use crate::core::assets::BASE_LAYOUT_NAME;
use crate::core::config;
use crate::core::layout::{load_layouts_from_dir, merge_layouts, LayoutDef, LayoutNode};

/// Load the effective layouts: the single embedded `Base` layout first, then
/// the JSONC files in the user layouts directory (downloaded and user files
/// override by name, with the embedded base always the fallback).
pub fn load_layout_defs() -> Vec<LayoutDef> {
    let layouts_dir = config::config_dir().join("layouts");
    merge_layouts(
        super::base_layout_defs(),
        load_layouts_from_dir(&layouts_dir),
    )
}

/// The single built-in layout shipped by the base build: one native `base`
/// widget node (sinf-backed, no widget pack required).
pub(crate) fn base_layout_defs() -> Vec<LayoutDef> {
    vec![LayoutDef {
        name: BASE_LAYOUT_NAME.to_string(),
        root: LayoutNode::Widget {
            name: "base".to_string(),
            options: None,
        },
    }]
}
