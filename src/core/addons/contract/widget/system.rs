//! Disk, network, process, battery and GPU structs for widget snapshots.

use serde::{Deserialize, Serialize};

/// One mounted filesystem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Disk {
    pub mount_point: String,
    pub total_space: u64,
    pub available_space: u64,
    pub used_space: u64,
    pub percent: f64,
    pub file_system: String,
    pub mount_options: String,
}

/// Per-device disk I/O counters and rates.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskIo {
    pub name: String,
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub read_speed: f64,
    pub write_speed: f64,
}

/// One network interface.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Network {
    pub name: String,
    pub received: u64,
    pub transmitted: u64,
    pub rx_speed: f64,
    pub tx_speed: f64,
    pub ip: Vec<String>,
}

/// One process row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f64,
    pub memory: u64,
    pub user_id: Option<String>,
    pub state: String,
    pub cmd: String,
    pub exe_path: Option<String>,
    pub parent_pid: Option<u32>,
    pub cmd_full: Vec<String>,
    pub start_time: u64,
    pub run_time: u64,
    pub effective_user_id: Option<String>,
    pub group_id: Option<String>,
    pub cwd: Option<String>,
    pub thread_count: u64,
    pub open_files: u64,
    pub open_files_limit: u64,
    pub disk_total_read_bytes: u64,
    pub disk_total_write_bytes: u64,
    pub session_id: Option<u32>,
}

/// One battery.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Battery {
    pub name: String,
    pub percentage: f32,
    pub state: String,
    pub time_to_full: Option<u64>,
    pub time_to_empty: Option<u64>,
    pub health: f32,
    pub cycle_count: Option<u64>,
}

/// One GPU.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gpu {
    pub name: String,
    pub usage: f64,
    pub temperature: f32,
    pub memory_total: u64,
    pub memory_used: u64,
}

/// Machine identity and OS information.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SinfInfo {
    pub hostname: String,
    pub os_version: String,
    pub kernel: String,
    pub desktop_env: String,
    pub shell: String,
    pub cpu_model: Option<String>,
    pub package_power_w: Option<f64>,
}
