//! Plugin host area: everything the kernel does to drive plugins.
//!
//! `manager` drives the plugin lifecycle against
//! `crate::core::plugins::runtime::HostState`; the kernel-side
//! `HostState`/`ExtensionHost` impls live under `core::state`.

mod manager;
pub mod runtime;

pub use manager::*;
