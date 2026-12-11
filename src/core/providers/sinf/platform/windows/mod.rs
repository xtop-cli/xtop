//! Windows fallback probes not covered by sinf.
//!
//! sinf resolves CPU/network/process/mount data on Windows; the battery
//! probe and the process SID→RID display mapping remain here.

mod battery;
mod users;

use crate::core::plugin_contract::model::GpuInfo;
use std::collections::HashMap;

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
