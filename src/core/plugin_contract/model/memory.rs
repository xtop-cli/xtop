//! Memory, swap, pressure and zram data.

#[derive(Debug, Clone, Default)]
pub struct MemoryInfo {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub free: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SwapInfo {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub percent: f64,
}

/// Extended memory information (`sinf::system::MemoryDetails`).
#[derive(Debug, Clone, Default)]
pub struct MemoryDetails {
    pub buffers: u64,
    pub cached: u64,
    pub shared: u64,
    pub slab_reclaimable: u64,
    /// Pressure stall information averages for CPU, memory and I/O.
    pub cpu_pressure: Option<PressureSample>,
    pub memory_pressure: Option<PressureSample>,
    pub io_pressure: Option<PressureSample>,
    pub zram: Vec<ZramInfo>,
    pub numa_nodes: usize,
}

/// One PSI pressure average.
#[derive(Debug, Clone, Copy, Default)]
pub struct PressureSample {
    pub avg10: f32,
    pub avg60: f32,
    pub avg300: f32,
}

/// A zram device.
#[derive(Debug, Clone, Default)]
pub struct ZramInfo {
    pub name: String,
    pub disk_size: u64,
    pub orig_data_size: u64,
    pub compr_data_size: u64,
    pub mem_used: u64,
    pub algorithm: Option<String>,
}
