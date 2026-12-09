//! Plugin host area: everything the kernel does to drive plugins.
//!
//! `manager` drives the plugin lifecycle against `xtop_plugin_api::HostState`;
//! the kernel-side `HostState`/`ExtensionHost` impls live under `core::state`.

mod manager;

pub use manager::*;
