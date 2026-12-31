//! Fallback probes for targets without a dedicated platform module.
//!
//! Only sinf data is available; batteries and GPU fallbacks stay empty.

mod cadence;
mod capabilities;

pub use cadence::{
    components_interval, cpu_details_interval, network_meta_ttl, tasks_refresh_needed,
};
pub use capabilities::{
    cpu_warmup_settle, gpu_refresh_by_default, gpu_temperature, gpu_usage, load_average,
    open_files_supported, process_state_supported, run_time, thread_count,
};

use std::collections::HashMap;
use xtop_addon_api::model::{BatteryInfo, GpuInfo};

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
