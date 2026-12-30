//! Loading layout definitions: the embedded base and user-provided files.
//!
//! Files are JSON/JSONC with a single layout per file (see `model.rs`).

mod defaults;
mod files;
mod parse;

#[cfg(test)]
mod tests;

pub use defaults::{default_layouts, DEFAULT_LAYOUT_SOURCES};
pub use files::{load_layouts_from_dir, merge_layouts};
pub use parse::{parse_layout, parse_layout_err};
