//! Linux fallback probes not covered by sinf.
//!
//! sinf resolves CPU/network/process/users/mount data on Linux; only the
//! battery probe and the sysfs GPU fallback remain here.

mod battery;
mod gpu;

pub use battery::read_batteries;
pub use gpu::read_gpu_info_from_sysfs;

use std::collections::HashMap;

/// Mount options: sinf resolves them on Linux (uniform fallback contract).
pub fn read_mount_options() -> HashMap<String, String> {
    HashMap::new()
}

/// Numeric uid string reported by sinf on unix.
pub fn read_process_user_id(process: &sinf::system::Process) -> Option<String> {
    process.user_id().map(|uid| uid.to_string())
}
