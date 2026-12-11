//! Kernel-local plugin protocol: the shared data model and host contract.
//!
//! This module is the internalized copy of `xtop-plugin-api`. The published
//! crate stays available for external plugin authors; the kernel keeps its own
//! copy so it no longer links the contract crate. Types, derives, serde and
//! method signatures are unchanged.
//!
//! Contract types used by both sides:
//!
//! - **Host** (the `xtop` kernel): discovers, registers and drives plugins.
//! - **Plugins** (the `xtop-cli/plugins` repo): implement [`Plugin`] against a
//!   [`HostState`] provided by the kernel.

pub mod model;

mod color;

mod capability;
mod context;
mod error;
mod host;
mod manifest;
mod plugin;
mod provider;
mod widget;

pub use capability::PluginCapability;
pub use color::hex_to_rgb;
pub use context::PluginContext;
pub use error::PluginError;
pub use host::{AlertThresholds, HostState, RuntimeConfig};
pub use manifest::PluginManifest;
pub use model::{
    BatteryInfo, CpuInfo, DiskDetails, DiskHealthInfo, DiskIOInfo, DiskInfo, GpuInfo, LoadAvg,
    MemoryDetails, MemoryInfo, NetworkDetails, NetworkInfo, PartitionInfo, PressureSample,
    ProcessDetails, ProcessInfo, RouteInfo, SwapInfo, SystemDetails, SystemInfo, SystemSnapshot,
    WirelessInfo, ZramInfo,
};
pub use plugin::Plugin;
pub use provider::SystemDataProvider;
pub use widget::PluginWidget;
