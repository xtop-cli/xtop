//! Fallback probes for fields sinf does not expose on a platform.
//!
//! Platform code lives in `linux/`, `macos/`, `windows/` and `fallback.rs`;
//! `cfg` dispatch is confined to this module. `shared/` holds probes used by
//! more than one platform. `capabilities/` tells the shared provider which
//! sinf placeholders to trust or skip on the current platform.

mod capabilities;
pub mod shared;

pub use capabilities::*;
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod fallback;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
pub use fallback::*;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(target_os = "windows")]
pub use windows::*;
