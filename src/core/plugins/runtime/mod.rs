//! Internal kernel plugin host interfaces.
//!
//! These traits and context types let the kernel's `PluginManager` drive the
//! native pack, runtime `process_json_v1` addons and WASM widget adapters.
//! They are not part of the public addon protocol: external addons and layers
//! speak the JSON/serde contracts of `xtop-addon-api` and `xtop-layer-api`.

mod capability;
mod context;
mod error;
mod host;
mod manifest;
mod plugin;
mod provider;
mod widget;

pub use capability::PluginCapability;
pub use context::PluginContext;
pub use error::PluginError;
pub use host::{AlertThresholds, HostState, RuntimeConfig};
pub use manifest::PluginManifest;
pub use plugin::Plugin;
pub use provider::SystemDataProvider;
pub use widget::PluginWidget;
