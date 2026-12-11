//! Wire contract for runtime widget addons (`wasm_v1`).
//!
//! Guests receive a [`State`] snapshot as JSON and answer with a [`DrawList`].
//! Coordinates are relative to the widget area, so consumers replay ops without
//! guests depending on the kernel or a TUI stack.

mod details;
mod draw;
mod manifest;
mod protocol;
mod snapshot;
mod state;
mod system;

#[cfg(test)]
mod tests;

pub use details::{
    Details, DiskDetails, DiskHealth, MemoryDetails, NetworkDetails, Partition, PressureSample,
    ProcessDetails, Route, Wireless, ZramInfo,
};
pub use draw::{Align, Border, Dataset, DrawList, Marker, Op, Rect, Span};
pub use manifest::Manifest;
#[allow(unused_imports)]
pub use protocol::{Request, Response};
pub use snapshot::{Cpu, Load, Memory, Snapshot, Swap};
pub use state::{Alerts, RuntimeConfig, State};
pub use system::{Battery, Disk, DiskIo, Gpu, Network, Process, SinfInfo};

/// Version of the guest-facing widget wire contract.
pub const ABI_VERSION: &str = "1";

/// 24-bit RGB color used by draw primitives.
pub type Color = [u8; 3];
