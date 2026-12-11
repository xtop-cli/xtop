//! Shared process filtering, sorting and limiting for TUI and CLI.

use crate::core::plugin_contract::model::{ProcessInfo, SystemSnapshot};
use crate::core::state::ProcessSortBy;

pub fn select_processes<'a>(
    snapshot: &'a SystemSnapshot,
    sort: ProcessSortBy,
    descending: bool,
    filter: &str,
    limit: usize,
) -> Vec<&'a ProcessInfo> {
    let needle = filter.trim().to_lowercase();
    let mut processes: Vec<&ProcessInfo> = snapshot
        .processes
        .iter()
        .filter(|process| needle.is_empty() || process.name.to_lowercase().contains(&needle))
        .collect();
    processes.sort_by(|a, b| {
        let order = match sort {
            ProcessSortBy::Cpu => a
                .cpu_usage
                .partial_cmp(&b.cpu_usage)
                .unwrap_or(std::cmp::Ordering::Equal),
            ProcessSortBy::Memory => a.memory.cmp(&b.memory),
            ProcessSortBy::Pid => a.pid.cmp(&b.pid),
            ProcessSortBy::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        };
        if descending {
            order.reverse()
        } else {
            order
        }
    });
    if limit > 0 {
        processes.truncate(limit);
    }
    processes
}
