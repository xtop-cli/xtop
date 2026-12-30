use sinf::system::System;
use xtop_addon_api::model::{LoadAvg, SystemInfo, SystemSnapshot};

/// Load averages and uptime only.
pub(crate) fn load_uptime() -> Result<(SystemSnapshot, SystemInfo), String> {
    let load = System::load_average().unwrap_or_default();
    let uptime = System::uptime().unwrap_or_default();
    let snapshot = SystemSnapshot {
        load_avg: LoadAvg {
            one: load.one,
            five: load.five,
            fifteen: load.fifteen,
        },
        uptime,
        ..Default::default()
    };
    Ok((snapshot, SystemInfo::default()))
}
