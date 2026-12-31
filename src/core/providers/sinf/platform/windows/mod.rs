//! Windows fallback probes not covered by sinf.
//!
//! sinf resolves CPU/network/process/mount data on Windows; the battery
//! probe and the process SID→RID display mapping remain here.

mod battery;
mod cadence;
mod capabilities;
mod cpu;
mod gpus;
mod users;

pub use cpu::{cpu_refresh_kind, CpuUsage};
pub use gpus::GpuSource;

pub use cadence::{
    components_interval, cpu_details_interval, network_meta_ttl, tasks_refresh_needed,
};
pub use capabilities::{
    cpu_warmup_settle, gpu_refresh_by_default, gpu_temperature, gpu_usage, load_average,
    open_files_supported, process_state_supported, run_time, thread_count,
};

use std::collections::HashMap;
use xtop_addon_api::model::GpuInfo;

pub use battery::read_batteries;
pub use users::read_process_user_id;

/// Mount options: sinf resolves them on Windows (uniform fallback contract).
pub fn read_mount_options() -> HashMap<String, String> {
    HashMap::new()
}

/// GPU fallback: no sysfs on Windows.
pub fn read_gpu_info_from_sysfs() -> Vec<GpuInfo> {
    Vec::new()
}
