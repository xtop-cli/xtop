//! macOS fallback probes not covered by sinf.
//!
//! sinf resolves CPU/network/process/users on macOS; mount options and the
//! battery probe remain platform-specific here.

mod battery;
mod mounts;

use crate::core::plugin_contract::model::GpuInfo;

pub use battery::read_batteries;
pub use mounts::read_mount_options;

/// GPU fallback: no sysfs on macOS.
pub fn read_gpu_info_from_sysfs() -> Vec<GpuInfo> {
    Vec::new()
}

/// Numeric uid string reported by sinf on unix.
pub fn read_process_user_id(process: &sinf::system::Process) -> Option<String> {
    process.user_id().map(|uid| uid.to_string())
}

#[cfg(test)]
mod live_tests {
    use super::*;

    #[test]
    fn live_mount_options_include_root() {
        assert!(read_mount_options().contains_key("/"));
    }

    #[test]
    fn live_battery_probe_does_not_crash() {
        let _ = read_batteries();
    }
}
