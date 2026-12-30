//! Layout render engine: splits rects and dispatches widget renderers.
//!
//! Widgets live in packs (see the `widgets` repo); the kernel resolves
//! `(pack, name)` at render time from the compile-time pack catalog
//! (`super::pack_table`). Plugin widgets ([`PluginWidget`]) keep precedence
//! over packs and can replace any name. Unknown names are reported once per
//! process (see [`unknown::warn_unknown_widget`]).

mod render;
mod tree;
mod unknown;

pub use render::{render_layout, render_named};
pub use tree::widget_node_options;

#[cfg(test)]
mod tests;
