//! System metrics provider for the `xtop` kernel.
//!
//! The real-time monitoring data comes from the `sinf` crate
//! (cross-platform) plus a small set of OS-specific probes defined under
//! [`platform`]. Platform modules must compile for every supported target and
//! fall back to empty/default values when the OS does not provide the data.

pub(crate) mod platform;

mod provider;

pub(crate) use provider::quick;
pub use provider::SinfProvider;
