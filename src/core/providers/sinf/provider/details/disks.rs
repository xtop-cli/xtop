use crate::core::plugin_contract::model::{DiskHealthInfo, PartitionInfo};
use sinf::disk::{DiskHealth, Partition};

pub(super) fn inode_fields(
    inodes: Option<sinf::disk::InodeUsage>,
) -> (Option<u64>, Option<u64>, Option<f64>) {
    match inodes {
        Some(inodes) => {
            let percent = if inodes.total > 0 {
                (inodes.total.saturating_sub(inodes.free)) as f64 / inodes.total as f64 * 100.0
            } else {
                0.0
            };
            (Some(inodes.total), Some(inodes.free), Some(percent))
        }
        None => (None, None, None),
    }
}

pub(super) fn map_health(health: &DiskHealth) -> DiskHealthInfo {
    DiskHealthInfo {
        healthy: health.healthy,
        temperature_c: health.temperature_celsius,
        wear_level_percent: health.wear_level_percent,
        power_on_hours: health.power_on_hours,
        reallocated_sectors: health.reallocated_sectors,
        pending_sectors: health.pending_sectors,
        media_errors: health.media_errors,
        model: health.model.clone(),
        serial: health.serial.clone(),
        firmware: health.firmware.clone(),
    }
}

pub(super) fn map_partition(partition: &Partition) -> PartitionInfo {
    PartitionInfo {
        name: partition.name.clone(),
        device: partition.device.to_string_lossy().to_string(),
        parent: partition.parent.clone(),
        number: partition.number,
        size_bytes: partition.size_bytes,
        read_only: partition.read_only,
        mount_point: partition
            .mount_point
            .as_ref()
            .map(|path| path.to_string_lossy().to_string()),
        file_system: partition.file_system.clone(),
        mount_options: partition.mount_options.clone(),
    }
}
