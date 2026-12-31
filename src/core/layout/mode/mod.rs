//! Layout modes and effective-layout detection.
//!
//! How the requested layout mode degrades depending on terminal size.

mod effective;
mod layout_mode;

#[cfg(test)]
mod tests;

pub use effective::{
    detect_effective_layout, layout_index_from_mode, layout_mode_for_name, mode_from_layout_index,
    EffectiveLayout,
};
pub use layout_mode::{LayoutMode, LAYOUT_MODE_NAMES};
