use sinf::system::System;
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

use super::super::super::platform;

/// Load averages and uptime only.
pub(crate) fn load_uptime() -> Result<(SystemSnapshot, SystemInfo), String> {
    let load = platform::load_average();
    let uptime = System::uptime().unwrap_or_default();
    let snapshot = SystemSnapshot {
        load_avg: load,
        uptime,
        ..Default::default()
    };
    Ok((snapshot, SystemInfo::default()))
}
