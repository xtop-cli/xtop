use std::path::PathBuf;

use crate::core::providers::sinf::platform;
use sinf::system::{Process, ProcessNetwork};
use xtop_addon_api::model::ProcessDetails;

pub(super) fn collect_one(
    process: &Process,
    network: Option<&ProcessNetwork>,
    open_files: &[PathBuf],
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
    let open_files: Vec<String> = if platform::open_files_supported() {
        open_files
            .iter()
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
        network_rx_bytes: network.map(|usage| usage.received_bytes),
        network_tx_bytes: network.map(|usage| usage.transmitted_bytes),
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
