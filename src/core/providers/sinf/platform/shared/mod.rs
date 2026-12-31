//! Shared probes used by more than one platform.

#[cfg(not(target_os = "windows"))]
mod cpu_usage;
mod env;
mod gpu;
#[cfg(not(target_os = "windows"))]
mod gpu_source;

#[cfg(not(target_os = "windows"))]
pub use cpu_usage::{cpu_refresh_kind, CpuUsage};
pub use env::{desktop_env, shell};
pub use gpu::*;
#[cfg(not(target_os = "windows"))]
pub use gpu_source::GpuSource;
