//! Fallback probes for fields sinf does not expose on a platform.
//!
//! Platform code lives in `linux/`, `macos/`, `windows/` and `fallback/`;
//! `cfg` dispatch is confined to this module. `shared/` holds probes used by
//! more than one platform. Each platform module owns its fallback probes and
//! its capability values/cadences, so changing one platform cannot break
//! another platform's compilation.

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod fallback;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
pub mod shared;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub use fallback::*;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(not(target_os = "windows"))]
pub use shared::{cpu_refresh_kind, CpuUsage, GpuSource};
#[cfg(target_os = "windows")]
pub use windows::*;
