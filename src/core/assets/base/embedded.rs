/// Name and source of the embedded base theme.
pub const BASE_THEME_NAME: &str = "x";
/// Display name and file stem of the embedded base layout.
pub const BASE_LAYOUT_NAME: &str = "Base";
pub const BASE_LAYOUT_STEM: &str = "base";
/// Catalog metadata for the embedded base assets.
pub const BASE_VERSION: &str = "1.0.0";
pub const BASE_AUTHOR: &str = "Xscriptor";
pub const BASE_LICENSE: &str = "GPL-3.0-or-later";
pub(super) const BASE_THEME_SOURCE: &str = include_str!("../../../../assets/themes/x.jsonc");
const BASE_LAYOUT_SOURCE: &str = include_str!("../../../../assets/layouts/base.jsonc");
const BASE_LAYOUT_SOURCES: &[(&str, &str)] = &[(BASE_LAYOUT_STEM, BASE_LAYOUT_SOURCE)];

/// Base theme source embedded in the binary (used by tests).
pub fn base_theme_source() -> &'static str {
    BASE_THEME_SOURCE
}

/// Base layout sources embedded in the binary (currently `Base` only).
pub fn base_layout_sources() -> &'static [(&'static str, &'static str)] {
    BASE_LAYOUT_SOURCES
}

/// Source of the embedded `Base` layout (used by `xtop layout show`).
pub fn base_layout_source() -> &'static str {
    BASE_LAYOUT_SOURCE
}
