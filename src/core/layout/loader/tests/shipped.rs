use std::path::Path;

use crate::core::layout::model::LayoutDef;

use super::super::{default_layouts, load_layouts_from_dir};

/// Parse every layout file shipped in `layouts/default/` from disk.
pub(super) fn shipped_layouts() -> Vec<LayoutDef> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/core/layout/layouts/default");
    load_layouts_from_dir(&dir)
}

pub(super) fn shipped(name: &str) -> LayoutDef {
    shipped_layouts()
        .into_iter()
        .find(|layout| layout.name == name)
        .unwrap_or_else(|| panic!("shipped layout '{name}' not found"))
}

#[test]
fn test_embedded_base_layout_is_dashboard() {
    let layouts = default_layouts();
    assert_eq!(layouts.len(), 1, "only the primary layout is embedded");
    assert_eq!(layouts[0].name, "Dashboard");
}

#[test]
fn test_all_shipped_layout_files_parse() {
    let layouts = shipped_layouts();
    assert_eq!(
        layouts.len(),
        10,
        "10 JSONC layout files ship in layouts/default"
    );
}
