//! Disk mounts and disk I/O output.

use crate::cli::format::format_bytes;
use crate::core::plugin_contract::model::SystemSnapshot;

pub(super) fn print_disks(snapshot: &SystemSnapshot) {
    if snapshot.disks.is_empty() {
        return;
    }
    println!("disks:");
    for disk in &snapshot.disks {
        let details = snapshot
            .details
            .disks
            .iter()
            .find(|details| details.mount_point == disk.mount_point);
        let kind = details
            .map(|details| format!(" [{}]", details.kind))
            .unwrap_or_default();
        let inodes = details
            .and_then(|details| details.inodes_percent)
            .map(|percent| format!(" inodes {percent:.0}%"))
            .unwrap_or_default();
        println!(
            "  {:<20} {} / {} ({:.1}%) {}{}{}",
            disk.mount_point,
            format_bytes(disk.used_space),
            format_bytes(disk.total_space),
            disk.percent,
            disk.file_system,
            kind,
            inodes
        );
    }
}

pub(super) fn print_disk_io(snapshot: &SystemSnapshot) {
    if snapshot.disk_io.is_empty() {
        return;
    }
    println!("disk_io:");
    for disk in &snapshot.disk_io {
        println!(
            "  {:<20} read {}/s write {}/s (total {} / {})",
            disk.name,
            format_bytes(disk.read_speed as u64),
            format_bytes(disk.write_speed as u64),
            format_bytes(disk.read_bytes),
            format_bytes(disk.write_bytes)
        );
    }
}
