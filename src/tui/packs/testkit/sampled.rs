//! Sampled snapshot variants with fabricated networks, disks and disk IO rows.

use xtop_addon_api::model::{DiskIOInfo, DiskInfo};

use super::constructors::network;
use super::fixtures::TinyState;

impl TinyState {
    /// A sampled state whose snapshot carries `networks` with the given
    /// names (cumulative bytes and rates grow with the index).
    pub fn sampled_networks(names: &[&str]) -> Self {
        let mut state = Self::sampled();
        state.snap.networks.clear();
        for (i, name) in names.iter().enumerate() {
            let i = i as u64;
            state.snap.networks.push(network(
                name,
                (i + 1) * 1024 * 1024,
                (i + 1) * 512 * 1024,
                (i + 1) as f64 * 40.0,
                (i + 1) as f64 * 20.0,
            ));
        }
        state
    }

    /// A sampled state whose snapshot carries `disks` with the given
    /// mounts (capacity grows with the index).
    pub fn sampled_disks(mounts: &[&str]) -> Self {
        let mut state = Self::sampled();
        state.snap.disks.clear();
        for (i, mount) in mounts.iter().enumerate() {
            let total = (i as u64 + 1) * 250 * 1024 * 1024 * 1024;
            let used = (i as u64 + 1) * 50 * 1024 * 1024 * 1024;
            state.snap.disks.push(DiskInfo {
                mount_point: mount.to_string(),
                total_space: total,
                available_space: total - used,
                used_space: used,
                percent: (used as f64 / total as f64) * 100.0,
                file_system: "ext4".to_string(),
                mount_options: "rw".to_string(),
            });
        }
        state
    }

    /// A sampled state whose snapshot carries per-device disk IO rows.
    pub fn sampled_disk_io(names: &[&str]) -> Self {
        let mut state = Self::sampled();
        state.snap.disk_io.clear();
        for (i, name) in names.iter().enumerate() {
            let i = i as u64;
            state.snap.disk_io.push(DiskIOInfo {
                name: name.to_string(),
                read_bytes: (i + 1) * 1024 * 1024 * 1024,
                write_bytes: (i + 1) * 512 * 1024 * 1024,
                read_speed: (i + 1) as f64 * 50.0,
                write_speed: (i + 1) as f64 * 25.0,
            });
        }
        state
    }
}
