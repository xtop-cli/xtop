//! Shared data model passed between host and plugins.
//!
//! The model is split by metric group. Every type is re-exported from this
//! module (and from the crate root), so the public paths stay
//! `crate::core::plugin_contract::model::<Type>` /
//! `crate::core::plugin_contract::<Type>`.

mod device;
mod disk;
mod memory;
mod network;
mod process;
mod system;

pub use self::device::{BatteryInfo, GpuInfo};
pub use self::disk::{DiskDetails, DiskHealthInfo, DiskIOInfo, DiskInfo, PartitionInfo};
pub use self::memory::{MemoryDetails, MemoryInfo, PressureSample, SwapInfo, ZramInfo};
pub use self::network::{NetworkDetails, NetworkInfo, RouteInfo, WirelessInfo};
pub use self::process::{ProcessDetails, ProcessInfo};
pub use self::system::{CpuInfo, LoadAvg, SystemInfo, SystemSnapshot};

/// Extended platform details collected from sinf.
#[derive(Debug, Clone, Default)]
pub struct SystemDetails {
    /// Extended memory breakdown and pressure (PSI) when available.
    pub memory: Option<MemoryDetails>,
    /// Per-mount extended disk details.
    pub disks: Vec<DiskDetails>,
    /// Per-interface extended network details.
    pub networks: Vec<NetworkDetails>,
    /// Extended per-process details for the processes present in the snapshot.
    pub processes: Vec<ProcessDetails>,
    /// System routes (IPv4/IPv6).
    pub routes: Vec<RouteInfo>,
    /// Configured DNS servers.
    pub dns_servers: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::{ProcessDetails, SystemSnapshot};

    #[test]
    fn snapshot_and_extended_details_are_default() {
        let snapshot = SystemSnapshot::default();
        assert!(snapshot.cpus.is_empty());
        assert!(snapshot.details.memory.is_none());
        assert!(snapshot.details.processes.is_empty());

        let process = ProcessDetails::default();
        assert_eq!(process.pid, 0);
        assert!(process.open_files.is_empty());
    }
}
