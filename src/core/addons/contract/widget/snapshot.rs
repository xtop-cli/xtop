//! Serializable mirror of the kernel system sample sent to widgets.

use serde::{Deserialize, Serialize};

use super::details::Details;
use super::system::{Battery, Disk, DiskIo, Gpu, Network, Process, SinfInfo};

/// One system sample for a widget tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub cpus: Vec<Cpu>,
    pub memory: Memory,
    pub swap: Swap,
    pub disks: Vec<Disk>,
    pub networks: Vec<Network>,
    pub processes: Vec<Process>,
    pub load: Load,
    pub uptime: u64,
    pub cpu_temp: f64,
    pub disk_io: Vec<DiskIo>,
    pub batteries: Vec<Battery>,
    pub gpus: Vec<Gpu>,
    pub sys: SinfInfo,
    /// Extended platform details; defaults to empty when not collected.
    #[serde(default)]
    pub details: Details,
}

/// One logical CPU.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cpu {
    pub name: String,
    pub usage: f64,
    pub cpu_id: usize,
    pub frequency: u64,
    pub governor: String,
    pub temp_c: Option<f32>,
}

/// RAM usage in bytes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memory {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub free: u64,
    pub percent: f64,
}

/// Swap usage in bytes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Swap {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub percent: f64,
}

/// Load averages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Load {
    pub one: f64,
    pub five: f64,
    pub fifteen: f64,
}
