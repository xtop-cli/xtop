//! Disk snapshot mapping.

use super::super::SinfProvider;
use crate::core::plugin_contract::model::DiskInfo;

pub(super) fn disks(provider: &SinfProvider) -> Vec<DiskInfo> {
    provider
        .disks
        .iter()
        .map(|disk| {
            let mount_point = disk.mount_point().to_string_lossy().to_string();
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total.saturating_sub(available);
            let options = disk.mount_options();
            let mount_options = if options.is_empty() {
                provider
                    .mount_options
                    .get(&mount_point)
                    .cloned()
                    .unwrap_or_default()
            } else {
                options.join(",")
            };
            DiskInfo {
                mount_point,
                total_space: total,
                available_space: available,
                used_space: used,
                percent: if total > 0 {
                    (used as f64 / total as f64) * 100.0
                } else {
                    0.0
                },
                file_system: disk.file_system().to_string_lossy().to_string(),
                mount_options,
            }
        })
        .collect()
}
