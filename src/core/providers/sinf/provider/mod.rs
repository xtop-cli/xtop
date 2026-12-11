//! sinf-backed system data provider.

use crate::core::plugin_contract::model::{BatteryInfo, DiskDetails, GpuInfo, SystemInfo};
use sinf::component::Components;
use sinf::disk::Disks;
use sinf::gpu::Gpus;
use sinf::network::Networks;
use sinf::system::{CpuDetails, MemoryDetails, System};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const DEFAULT_MAX_PROCESSES: usize = 200;

/// Slow disk details (SMART, partitions) refresh cadence.
const DISK_DETAILS_INTERVAL: Duration = Duration::from_secs(30);
/// Battery probe cadence (runs `pmset` on macOS, sysfs/power APIs elsewhere).
const BATTERIES_INTERVAL: Duration = Duration::from_secs(15);
/// Platform mount-options fallback cadence (used only when sinf has none).
const MOUNT_OPTIONS_INTERVAL: Duration = Duration::from_secs(30);
/// Native GPU fallback cadence (nvidia-smi/sysfs when sinf lists no GPUs).
const GPU_FALLBACK_INTERVAL: Duration = Duration::from_secs(30);

pub struct SinfProvider {
    sys: System,
    disks: Disks,
    networks: Networks,
    components: Components,
    gpus: Gpus,
    cpu_details: CpuDetails,
    memory_details: MemoryDetails,
    disk_details: Vec<DiskDetails>,
    batteries: Vec<BatteryInfo>,
    mount_options: HashMap<String, String>,
    fallback_gpus: Vec<GpuInfo>,
    last_disk_details: Instant,
    last_batteries: Option<Instant>,
    last_mount_options: Option<Instant>,
    last_fallback_gpus: Option<Instant>,
    net_rx_speed: HashMap<String, f64>,
    net_tx_speed: HashMap<String, f64>,
    disk_read_speed: HashMap<String, f64>,
    disk_write_speed: HashMap<String, f64>,
    last_refresh: Instant,
    cached_sys_info: SystemInfo,
    max_processes: usize,
}

impl Default for SinfProvider {
    fn default() -> Self {
        Self::new()
    }
}

mod construct;
mod details;
mod probes;
mod queries;
mod rates;
mod refresh;
mod snapshot;
mod system_info;
mod trait_impl;
