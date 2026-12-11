//! Memory and swap snapshot mapping.

use super::super::SinfProvider;
use crate::core::plugin_contract::model::{MemoryInfo, SwapInfo};

pub(super) fn memory(provider: &SinfProvider) -> (MemoryInfo, SwapInfo) {
    let total = provider.sys.total_memory();
    let used = provider.sys.used_memory();
    let memory = MemoryInfo {
        total,
        used,
        available: provider.sys.available_memory(),
        free: provider.sys.free_memory(),
        percent: percent(used, total),
    };
    let total_swap = provider.sys.total_swap();
    let used_swap = provider.sys.used_swap();
    let swap = SwapInfo {
        total: total_swap,
        used: used_swap,
        free: provider.sys.free_swap(),
        percent: percent(used_swap, total_swap),
    };
    (memory, swap)
}

fn percent(used: u64, total: u64) -> f64 {
    if total > 0 {
        (used as f64 / total as f64) * 100.0
    } else {
        0.0
    }
}
