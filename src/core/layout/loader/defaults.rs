use crate::core::layout::model::LayoutDef;

use super::parse::parse_layout;

/// Base layout asset embedded in the module.
///
/// Only the primary Dashboard layout stays embedded. The other mode layouts,
/// the detail presets and the community layouts are plain JSONC files under
/// `layouts/` and are downloaded on demand from the official catalog into the
/// user config directory.
pub const DEFAULT_LAYOUT_SOURCES: &[(&str, &str)] = &[(
    "dashboard",
    include_str!("../layouts/default/dashboard.jsonc"),
)];

/// Parse the embedded base layout (Dashboard).
pub fn default_layouts() -> Vec<LayoutDef> {
    DEFAULT_LAYOUT_SOURCES
        .iter()
        .map(|(_, src)| parse_layout(src).expect("embedded default layout assets must parse"))
        .collect()
}
