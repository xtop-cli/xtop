//! Disk I/O snapshot mapping.

use super::super::SinfProvider;
use crate::core::plugin_contract::model::DiskIOInfo;

impl SinfProvider {
    pub(crate) fn disk_io_inner(&self) -> Vec<DiskIOInfo> {
        self.disks
            .iter()
            .map(|disk| {
                let name = disk.mount_point().to_string_lossy().to_string();
                let usage = disk.usage();
                DiskIOInfo {
                    read_speed: self.disk_read_speed.get(&name).copied().unwrap_or(0.0),
                    write_speed: self.disk_write_speed.get(&name).copied().unwrap_or(0.0),
                    name,
                    read_bytes: usage.total_read_bytes,
                    write_bytes: usage.total_written_bytes,
                }
            })
            .collect()
    }
}
