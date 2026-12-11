//! Process snapshot mapping.

mod row;

use super::super::details;
use super::super::SinfProvider;
use crate::core::plugin_contract::model::{ProcessDetails, ProcessInfo};

pub(super) fn processes(provider: &SinfProvider) -> (Vec<ProcessInfo>, Vec<ProcessDetails>) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut processes: Vec<ProcessInfo> = provider
        .sys
        .processes()
        .iter()
        .map(|(pid, process)| row::row(*pid, process, now))
        .collect();
    processes.sort_by(|a, b| {
        b.cpu_usage
            .partial_cmp(&a.cpu_usage)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    processes.truncate(provider.max_processes);
    let details = details::collect_process_details(
        &provider.sys,
        &processes,
        details::MAX_DETAILED_PROCESSES,
        details::MAX_DETAILED_NET_PROCESSES,
        details::MAX_DETAILED_OPEN_FILE_PROCESSES,
    );
    (processes, details)
}
