//! Extended platform details carried on a widget snapshot.

use serde::{Deserialize, Serialize};

/// Extended platform details container.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Details {
    pub memory: Option<MemoryDetails>,
    pub disks: Vec<DiskDetails>,
    pub networks: Vec<NetworkDetails>,
    pub processes: Vec<ProcessDetails>,
    pub routes: Vec<Route>,
    pub dns_servers: Vec<String>,
}

/// Memory breakdown, pressure and zram details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryDetails {
    pub buffers: u64,
    pub cached: u64,
    pub shared: u64,
    pub slab_reclaimable: u64,
    pub cpu_pressure: Option<PressureSample>,
    pub memory_pressure: Option<PressureSample>,
    pub io_pressure: Option<PressureSample>,
    pub zram: Vec<ZramInfo>,
    pub numa_nodes: usize,
}

/// One PSI pressure sample.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct PressureSample {
    pub avg10: f32,
    pub avg60: f32,
    pub avg300: f32,
}

/// One zram device.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZramInfo {
    pub name: String,
    pub disk_size: u64,
    pub orig_data_size: u64,
    pub compr_data_size: u64,
    pub mem_used: u64,
    pub algorithm: Option<String>,
}

/// Inode, health and partition details for one mount.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiskDetails {
    pub mount_point: String,
    pub kind: String,
    pub inodes_total: Option<u64>,
    pub inodes_free: Option<u64>,
    pub inodes_percent: Option<f64>,
    pub health: Option<DiskHealth>,
    pub partitions: Vec<Partition>,
}

/// SMART-style disk health.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiskHealth {
    pub healthy: Option<bool>,
    pub temperature_c: Option<f32>,
    pub wear_level_percent: Option<f32>,
    pub power_on_hours: Option<u64>,
    pub reallocated_sectors: Option<u64>,
    pub pending_sectors: Option<u64>,
    pub media_errors: Option<u64>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub firmware: Option<String>,
}

/// One disk partition.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Partition {
    pub name: String,
    pub device: String,
    pub parent: Option<String>,
    pub number: Option<u32>,
    pub size_bytes: u64,
    pub read_only: bool,
    pub mount_point: Option<String>,
    pub file_system: Option<String>,
    pub mount_options: Vec<String>,
}

/// MAC and wireless details for one interface.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NetworkDetails {
    pub name: String,
    pub mac: String,
    pub wireless: Option<Wireless>,
}

/// Wireless link details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Wireless {
    pub ssid: Option<String>,
    pub signal_dbm: Option<i32>,
    pub link_quality: Option<u8>,
    pub frequency_mhz: Option<u32>,
}

/// Per-process extended details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProcessDetails {
    pub pid: u32,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub read_syscalls: u64,
    pub write_syscalls: u64,
    pub priority: Option<i32>,
    pub nice: Option<i32>,
    pub affinity: Option<Vec<usize>>,
    pub security_context: Option<String>,
    pub cgroup_memory_total: Option<u64>,
    pub cgroup_memory_rss: Option<u64>,
    pub network_rx_bytes: Option<u64>,
    pub network_tx_bytes: Option<u64>,
    pub thread_kind: Option<String>,
    pub open_files: Vec<String>,
    pub namespaces: Vec<String>,
}

/// One routing table entry.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Route {
    pub destination: String,
    pub gateway: String,
    pub interface: String,
    pub metric: Option<u32>,
    pub prefix_length: Option<u8>,
    pub flags: u32,
}
