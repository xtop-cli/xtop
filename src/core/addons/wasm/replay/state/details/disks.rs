use xtop_addon_api::model::DiskDetails;
use xtop_addon_api::widget as c;

pub(super) fn disks_to_contract(disks: &[DiskDetails]) -> Vec<c::DiskDetails> {
    disks
        .iter()
        .map(|disk| c::DiskDetails {
            mount_point: disk.mount_point.clone(),
            kind: disk.kind.clone(),
            inodes_total: disk.inodes_total,
            inodes_free: disk.inodes_free,
            inodes_percent: disk.inodes_percent,
            health: disk.health.as_ref().map(|health| c::DiskHealth {
                healthy: health.healthy,
                temperature_c: health.temperature_c,
                wear_level_percent: health.wear_level_percent,
                power_on_hours: health.power_on_hours,
                reallocated_sectors: health.reallocated_sectors,
                pending_sectors: health.pending_sectors,
                media_errors: health.media_errors,
                model: health.model.clone(),
                serial: health.serial.clone(),
                firmware: health.firmware.clone(),
            }),
            partitions: disk
                .partitions
                .iter()
                .map(|partition| c::Partition {
                    name: partition.name.clone(),
                    device: partition.device.clone(),
                    parent: partition.parent.clone(),
                    number: partition.number,
                    size_bytes: partition.size_bytes,
                    read_only: partition.read_only,
                    mount_point: partition.mount_point.clone(),
                    file_system: partition.file_system.clone(),
                    mount_options: partition.mount_options.clone(),
                })
                .collect(),
        })
        .collect()
}
