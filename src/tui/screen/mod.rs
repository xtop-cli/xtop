//! Screen renderer: dispatches to layouts, fullscreen, overlays and the
//! minimal view. Data widgets are drawn through the widget packs resolved by
//! the engine; overlays (help/palette) are kernel-owned.

mod addon_action;
mod notice;
pub(crate) mod plugins;
mod render;
mod search;
mod views;

pub use render::render;
