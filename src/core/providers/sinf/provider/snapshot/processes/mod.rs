//! Process snapshot mapping.

use super::super::details;
use super::super::SinfProvider;
use sinf::system::{Pid, Process};
use xtop_addon_api::model::{ProcessDetails, ProcessInfo};

pub(super) fn processes(provider: &SinfProvider) -> (Vec<ProcessInfo>, Vec<ProcessDetails>) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut refs: Vec<(&Pid, &Process)> = provider.sys.processes().iter().collect();
    refs.sort_by(|a, b| b.1.cpu_usage().total_cmp(&a.1.cpu_usage()));
    refs.truncate(provider.max_processes);
    let processes = provider.process_cache.borrow_mut().rows(&refs, now);
    let details = provider.detail_cache.borrow_mut().collect(
        &provider.sys,
        &processes,
        details::MAX_DETAILED_PROCESSES,
        details::MAX_DETAILED_NET_PROCESSES,
        details::MAX_DETAILED_OPEN_FILE_PROCESSES,
    );
    (processes, details)
}
