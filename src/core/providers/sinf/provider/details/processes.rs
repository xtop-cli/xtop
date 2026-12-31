use crate::core::providers::sinf::platform;
use sinf::system::Process;
use xtop_addon_api::model::ProcessDetails;

#[cfg(test)]
use super::common::MAX_OPEN_FILES_PER_PROCESS;
#[cfg(test)]
use sinf::system::{Pid, System};
#[cfg(test)]
use xtop_addon_api::model::ProcessInfo;

pub(super) fn collect_one(
    process: &Process,
    with_network: bool,
    with_open_files: bool,
    max_open_files: usize,
) -> ProcessDetails {
    let io = process.io();
    let (io_read_bytes, io_write_bytes, read_syscalls, write_syscalls) = io
        .map(|io| (io.read_bytes, io.write_bytes, io.syscr, io.syscw))
        .unwrap_or_default();
    let (cgroup_memory_total, cgroup_memory_rss) = match process.cgroup_limits() {
        Some(limits) => (Some(limits.total_memory), Some(limits.rss)),
        None => (None, None),
    };
    let network = if with_network {
        process.network_usage()
    } else {
        None
    };
    let open_files = if with_open_files && platform::open_files_supported() {
        process
            .open_files_list()
            .unwrap_or_default()
            .into_iter()
            .take(max_open_files)
            .map(|path| path.to_string_lossy().to_string())
            .collect()
    } else {
        Vec::new()
    };
    ProcessDetails {
        pid: process.pid().as_u32(),
        io_read_bytes,
        io_write_bytes,
        read_syscalls,
        write_syscalls,
        priority: process.priority(),
        nice: process.nice(),
        affinity: process.affinity(),
        security_context: process.security_context(),
        cgroup_memory_total,
        cgroup_memory_rss,
        network_rx_bytes: network.map(|network| network.received_bytes),
        network_tx_bytes: network.map(|network| network.transmitted_bytes),
        thread_kind: process.thread_kind().map(|kind| format!("{kind:?}")),
        open_files,
        namespaces: process
            .namespaces()
            .unwrap_or_default()
            .into_iter()
            .map(|namespace| format!("{}:{}", namespace.kind, namespace.inode))
            .collect(),
    }
}

/// Collect extended details for the processes kept in the snapshot.
#[cfg(test)]
pub(crate) fn collect_process_details(
    sys: &System,
    procs: &[ProcessInfo],
    max_detailed: usize,
    max_network: usize,
    max_open_files: usize,
) -> Vec<ProcessDetails> {
    procs
        .iter()
        .enumerate()
        .filter_map(|(rank, info)| {
            if rank >= max_detailed {
                return None;
            }
            let process = sys.process(Pid::from_u32(info.pid))?;
            Some(collect_one(
                process,
                rank < max_network,
                rank < max_open_files,
                MAX_OPEN_FILES_PER_PROCESS,
            ))
        })
        .collect()
}
