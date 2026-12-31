//! Discovery and the plugin adapter for the external WASM widget helper.

mod discover;
mod load;
mod plugin;
mod reload;
mod widget;

pub(crate) use discover::{discover, host_available, load_wasm};
#[cfg(test)]
pub(crate) use load::Launcher;
pub(crate) use widget::WasmWidgetPlugin;
