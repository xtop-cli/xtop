//! System identity, CPU rows and the per-tick snapshot container.

use super::{
    BatteryInfo, DiskIOInfo, DiskInfo, GpuInfo, MemoryInfo, NetworkInfo, ProcessInfo, SwapInfo,
    SystemDetails,
};

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub name: String,
    pub usage: f64,
    pub cpu_id: usize,
    pub frequency: u64,
    pub governor: String,
    /// Per-core temperature in °C when the platform provides it.
    ///
    /// Linux populates it from the `coretemp` sensors when a per-core
    /// sensor exists and maps 1:1 onto the logical cores (see the kernel
    /// docs); macOS (no public per-core keys) and Windows (thermal zones
    /// are aggregate only) leave `None`. `None` means "not available" —
    /// widgets must hide the value gracefully.
    pub temp_c: Option<f32>,
}

#[derive(Debug, Clone, Default)]
pub struct LoadAvg {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SystemInfo {
    pub hostname: String,
    pub os_version: String,
    pub kernel: String,
    pub desktop_env: String,
    pub shell: String,

    /// CPU model / brand string (e.g. "Intel(R) Core(TM) i7-14650HX") when
    /// the platform reports it; `None` otherwise.
    ///
    /// Filled from the sinf CPU brand of the first logical core on every
    /// platform sinf covers (a library fact, not an OS-specific probe);
    /// `None` when sinf reports an empty brand. Widgets may show it in a
    /// title or spec line and must hide the value when `None`.
    pub cpu_model: Option<String>,

    /// Instantaneous package power draw in watts when the machine exposes a
    /// readable RAPL energy source; `None` otherwise.
    ///
    /// Linux fills it from the Intel RAPL package energy counters read at the
    /// kernel refresh cadence (see the api data model for the exact sources);
    /// macOS and Windows have no public package-power source and fallback
    /// platforms keep `None`. The caller must never fabricate the value —
    /// `None` means "not measurable", and widgets hide the readout.
    pub package_power_w: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct SystemSnapshot {
    pub cpus: Vec<CpuInfo>,
    pub memory: MemoryInfo,
    pub swap: SwapInfo,
    pub disks: Vec<DiskInfo>,
    pub networks: Vec<NetworkInfo>,
    pub processes: Vec<ProcessInfo>,
    pub load_avg: LoadAvg,
    pub uptime: u64,
    pub cpu_temp: f64,
    pub disk_io: Vec<DiskIOInfo>,
    pub batteries: Vec<BatteryInfo>,
    pub gpus: Vec<GpuInfo>,
    pub sys_info: SystemInfo,
    /// Extended sinf-backed details (memory breakdown/pressure, disk
    /// health/inodes, per-interface wireless, per-process I/O/priority/...).
    ///
    /// Optional data: platforms or providers that cannot collect a value
    /// leave it `None`/empty. Consumers must degrade gracefully.
    pub details: SystemDetails,
}
