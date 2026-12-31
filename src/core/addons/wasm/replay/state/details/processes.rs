use xtop_addon_api::model::ProcessDetails;
use xtop_addon_api::widget as c;

pub(super) fn processes_to_contract(processes: &[ProcessDetails]) -> Vec<c::ProcessDetails> {
    processes
        .iter()
        .map(|process| c::ProcessDetails {
            pid: process.pid,
            io_read_bytes: process.io_read_bytes,
            io_write_bytes: process.io_write_bytes,
            read_syscalls: process.read_syscalls,
            write_syscalls: process.write_syscalls,
            priority: process.priority,
            nice: process.nice,
            affinity: process.affinity.clone(),
            security_context: process.security_context.clone(),
            cgroup_memory_total: process.cgroup_memory_total,
            cgroup_memory_rss: process.cgroup_memory_rss,
            network_rx_bytes: process.network_rx_bytes,
            network_tx_bytes: process.network_tx_bytes,
            thread_kind: process.thread_kind.clone(),
            open_files: process.open_files.clone(),
            namespaces: process.namespaces.clone(),
        })
        .collect()
}
