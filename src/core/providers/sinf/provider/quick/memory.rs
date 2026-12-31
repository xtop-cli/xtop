use sinf::system::{MemoryRefreshKind, RefreshKind, System};
use xtop_addon_api::model::{MemoryInfo, SwapInfo, SystemDetails, SystemInfo, SystemSnapshot};

use super::super::details::map_memory;

pub(crate) fn memory() -> Result<(SystemSnapshot, SystemInfo), String> {
    let sys = System::new_with_specifics(
        RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
    )
    .map_err(|error| error.to_string())?;
    let total = sys.total_memory();
    let used = sys.used_memory();
    let memory = MemoryInfo {
        total,
        used,
        available: sys.available_memory(),
        free: sys.free_memory(),
        percent: percent(used, total),
    };
    let total_swap = sys.total_swap();
    let used_swap = sys.used_swap();
    let swap = SwapInfo {
        total: total_swap,
        used: used_swap,
        free: sys.free_swap(),
        percent: percent(used_swap, total_swap),
    };
    let details = sys.memory_details();
    let snapshot = SystemSnapshot {
        memory,
        swap,
        details: SystemDetails {
            memory: map_memory(&details),
            ..Default::default()
        },
        ..Default::default()
    };
    Ok((snapshot, SystemInfo::default()))
}

fn percent(used: u64, total: u64) -> f64 {
    if total > 0 {
        (used as f64 / total as f64) * 100.0
    } else {
        0.0
    }
}
