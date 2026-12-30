//! Help widget: keybinding reference overlay.
//!
//! Built from the *live* `Keybindings` (config-driven), so remapped keys are
//! always reflected here.
//!
//! Chrome (DR-UX3): title and key spans use the accent role, separators and
//! secondary notes the dim role, and the block border follows the user's
//! global `style.borders` choice — same look as widget frames.

mod keybindings;
mod layouts;
mod render;

pub use render::render;
