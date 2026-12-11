use crate::core::plugin_contract::model::{DiskDetails, DiskHealthInfo};
use sinf::disk::Disks;

use super::disks::{inode_fields, map_health, map_partition};

/// Collect the slow disk details (kind, inodes, SMART health, partitions).
pub(crate) fn collect_disk_details(disks: &Disks) -> Vec<DiskDetails> {
    let partitions = disks.partitions();
    let mut health_by_name: std::collections::HashMap<String, Option<DiskHealthInfo>> =
        std::collections::HashMap::new();
    disks
        .iter()
        .map(|disk| {
            let mount_point = disk.mount_point().to_string_lossy().to_string();
            let name = disk.name().to_string_lossy().to_string();
            let health = health_by_name
                .entry(name)
                .or_insert_with(|| disk.health().map(|health| map_health(&health)))
                .clone();
            let (inodes_total, inodes_free, inodes_percent) = inode_fields(disk.inodes());
            DiskDetails {
                mount_point: mount_point.clone(),
                kind: disk.kind().to_string(),
                inodes_total,
                inodes_free,
                inodes_percent,
                health,
                partitions: partitions
                    .iter()
                    .filter(|partition| {
                        partition.mount_point.as_deref() == Some(disk.mount_point())
                    })
                    .map(map_partition)
                    .collect(),
            }
        })
        .collect()
}

/// Refresh the cheap disk fields between slow detail passes.
pub(crate) fn refresh_disk_usage(disks: &Disks, details: &mut [DiskDetails]) {
    for detail in details.iter_mut() {
        let Some(disk) = disks
            .iter()
            .find(|disk| disk.mount_point().to_string_lossy() == detail.mount_point)
        else {
            continue;
        };
        detail.kind = disk.kind().to_string();
        let (inodes_total, inodes_free, inodes_percent) = inode_fields(disk.inodes());
        detail.inodes_total = inodes_total;
        detail.inodes_free = inodes_free;
        detail.inodes_percent = inodes_percent;
    }
}
