use xtop_addon_api::model::{DiskIOInfo, DiskInfo};
use xtop_addon_api::widget as c;

pub(super) fn disks_to_contract(disks: &[DiskInfo]) -> Vec<c::Disk> {
    disks
        .iter()
        .map(|disk| c::Disk {
            mount_point: disk.mount_point.clone(),
            total_space: disk.total_space,
            available_space: disk.available_space,
            used_space: disk.used_space,
            percent: disk.percent,
            file_system: disk.file_system.clone(),
            mount_options: disk.mount_options.clone(),
        })
        .collect()
}

pub(super) fn disk_io_to_contract(disk_io: &[DiskIOInfo]) -> Vec<c::DiskIo> {
    disk_io
        .iter()
        .map(|io| c::DiskIo {
            name: io.name.clone(),
            read_bytes: io.read_bytes,
            write_bytes: io.write_bytes,
            read_speed: io.read_speed,
            write_speed: io.write_speed,
        })
        .collect()
}
