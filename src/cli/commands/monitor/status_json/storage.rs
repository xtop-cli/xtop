//! Disk and disk I/O JSON sections.

use crate::cli::format::finite;
use serde_json::{json, Value};
use xtop_addon_api::model::{DiskHealthInfo, SystemSnapshot};

pub(super) fn disks_value(snapshot: &SystemSnapshot) -> Vec<Value> {
    snapshot
        .disks
        .iter()
        .map(|disk| {
            let details = snapshot
                .details
                .disks
                .iter()
                .find(|details| details.mount_point == disk.mount_point);
            json!({
                "mount_point": disk.mount_point,
                "file_system": disk.file_system,
                "mount_options": disk.mount_options,
                "total_bytes": disk.total_space,
                "used_bytes": disk.used_space,
                "available_bytes": disk.available_space,
                "percent": finite(disk.percent),
                "kind": details.map(|details| details.kind.clone()),
                "inodes_total": details.and_then(|details| details.inodes_total),
                "inodes_free": details.and_then(|details| details.inodes_free),
                "inodes_percent": details.and_then(|details| details.inodes_percent).map(finite),
                "health": details.and_then(|details| details.health.as_ref()).map(disk_health_value),
                "partitions": details.map(|details| details.partitions.iter().map(|partition| json!({
                    "name": partition.name,
                    "device": partition.device,
                    "parent": partition.parent,
                    "number": partition.number,
                    "size_bytes": partition.size_bytes,
                    "read_only": partition.read_only,
                    "mount_point": partition.mount_point,
                    "file_system": partition.file_system,
                    "mount_options": partition.mount_options,
                })).collect::<Vec<_>>()).unwrap_or_default(),
            })
        })
        .collect()
}

pub(super) fn disk_io_value(snapshot: &SystemSnapshot) -> Vec<Value> {
    snapshot
        .disk_io
        .iter()
        .map(|disk| {
            json!({
                "name": disk.name,
                "read_bytes": disk.read_bytes,
                "write_bytes": disk.write_bytes,
                "read_bytes_per_second": finite(disk.read_speed),
                "write_bytes_per_second": finite(disk.write_speed),
            })
        })
        .collect()
}

fn disk_health_value(health: &DiskHealthInfo) -> Value {
    json!({
        "healthy": health.healthy,
        "temperature_c": health.temperature_c,
        "wear_level_percent": health.wear_level_percent,
        "power_on_hours": health.power_on_hours,
        "reallocated_sectors": health.reallocated_sectors,
        "pending_sectors": health.pending_sectors,
        "media_errors": health.media_errors,
        "model": health.model,
        "serial": health.serial,
        "firmware": health.firmware,
    })
}
