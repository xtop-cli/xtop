//! Base assets shipped with the binary.
//!
//! Only the `x` theme and the native `Base` layout stay embedded. Every other
//! theme or layout is external and is installed on demand from the official
//! catalog (or added by the user) into the user config directory.

mod embedded;
mod seeding;
#[cfg(test)]
mod tests;

pub use embedded::{
    base_layout_source, base_layout_sources, base_theme_source, BASE_AUTHOR, BASE_LAYOUT_NAME,
    BASE_LAYOUT_STEM, BASE_LICENSE, BASE_THEME_NAME, BASE_VERSION,
};
pub use seeding::{
    ensure_default_assets, generate_base_config, layouts_dir, themes_dir, SeededPath,
};
