//! Disk, I/O, health and partition data.

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
    pub used_space: u64,
    pub percent: f64,
    pub file_system: String,
    pub mount_options: String,
}

#[derive(Debug, Clone)]
pub struct DiskIOInfo {
    pub name: String,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub read_speed: f64,
    pub write_speed: f64,
}

/// Extended details for one mounted disk.
#[derive(Debug, Clone, Default)]
pub struct DiskDetails {
    pub mount_point: String,
    /// Disk kind (HDD, SSD, External, Network, ...).
    pub kind: String,
    pub inodes_total: Option<u64>,
    pub inodes_free: Option<u64>,
    pub inodes_percent: Option<f64>,
    pub health: Option<DiskHealthInfo>,
    pub partitions: Vec<PartitionInfo>,
}

/// Disk health/SMART data when the platform or permissions expose it.
#[derive(Debug, Clone, Default)]
pub struct DiskHealthInfo {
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
#[derive(Debug, Clone, Default)]
pub struct PartitionInfo {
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
