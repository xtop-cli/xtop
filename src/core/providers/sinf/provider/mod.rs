//! sinf-backed system data provider.

use super::platform;
use sinf::component::Components;
use sinf::disk::Disks;
use sinf::network::Networks;
use sinf::system::{CpuDetails, MemoryDetails, System};
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use xtop_addon_api::model::{BatteryInfo, DiskDetails, GpuInfo, SystemInfo};

pub const DEFAULT_MAX_PROCESSES: usize = 200;

/// Slow disk details (SMART, partitions) refresh cadence.
const DISK_DETAILS_INTERVAL: Duration = Duration::from_secs(30);
/// Battery probe cadence (runs `pmset` on macOS, sysfs/power APIs elsewhere).
const BATTERIES_INTERVAL: Duration = Duration::from_secs(15);
/// Platform mount-options fallback cadence (used only when sinf has none).
const MOUNT_OPTIONS_INTERVAL: Duration = Duration::from_secs(30);
/// Native GPU fallback cadence (nvidia-smi/sysfs when sinf lists no GPUs).
const GPU_FALLBACK_INTERVAL: Duration = Duration::from_secs(30);
/// Component temperature refresh cadence (CPU temperature still updates each tick).
const COMPONENTS_INTERVAL: Duration = Duration::from_secs(5);
/// Thread-count refresh cadence for the kept top processes.
const TASKS_INTERVAL: Duration = Duration::from_secs(5);
/// CPU details (governor/frequency/temperature/power) refresh cadence.
const CPU_DETAILS_INTERVAL: Duration = Duration::from_secs(2);

pub struct SinfProvider {
    sys: System,
    disks: Disks,
    networks: Networks,
    components: Components,
    gpus: platform::GpuSource,
    cpu_usage: platform::CpuUsage,
    cpu_usages: Vec<f64>,
    cpu_details: CpuDetails,
    memory_details: MemoryDetails,
    disk_details: Vec<DiskDetails>,
    batteries: Vec<BatteryInfo>,
    mount_options: HashMap<String, String>,
    fallback_gpus: Vec<GpuInfo>,
    gpu_details: bool,
    last_disk_details: Instant,
    last_components: Option<Instant>,
    last_tasks: Option<Instant>,
    last_cpu_details: Option<Instant>,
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
    process_cache: RefCell<process_cache::ProcessCache>,
    detail_cache: RefCell<details::DetailCache>,
    network_meta: details::NetworkMetaCache,
}

impl Default for SinfProvider {
    fn default() -> Self {
        Self::new()
    }
}

mod construct;
mod details;
mod probes;
mod process_cache;
mod queries;
pub(crate) mod quick;
mod rates;
mod refresh;
mod snapshot;
mod system_info;
mod trait_impl;
