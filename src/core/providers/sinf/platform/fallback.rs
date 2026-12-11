//! Fallback probes for targets without a dedicated platform module.
//!
//! Only sinf data is available; batteries and GPU fallbacks stay empty.

use crate::core::plugin_contract::model::{BatteryInfo, GpuInfo};
use std::collections::HashMap;

pub fn read_batteries() -> Vec<BatteryInfo> {
    Vec::new()
}

pub fn read_gpu_info_from_sysfs() -> Vec<GpuInfo> {
    Vec::new()
}

pub fn read_mount_options() -> HashMap<String, String> {
    HashMap::new()
}

/// Numeric uid string reported by sinf on unix.
pub fn read_process_user_id(process: &sinf::system::Process) -> Option<String> {
    process.user_id().map(|uid| uid.to_string())
}
