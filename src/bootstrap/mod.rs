//! Bootstrap: assemble the live application state for a command run.

mod layouts;
mod plugins;
mod state;
mod widgets;

#[cfg(test)]
mod tests;

pub(crate) use layouts::base_layout_defs;
pub use layouts::load_layout_defs;
pub(crate) use plugins::build_plugin_manager;
pub use state::initialize_state;
pub(crate) use widgets::register_wasm_widgets;
