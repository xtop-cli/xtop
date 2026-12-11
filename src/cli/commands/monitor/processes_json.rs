//! Process selection and JSON encoding for `xtop processes` and watch.

use std::collections::HashMap;

use crate::cli::format::finite;
use crate::core::plugin_contract::model::{ProcessDetails, ProcessInfo, SystemSnapshot};
use crate::core::state::{select_processes, ProcessSortBy};
use serde_json::{json, Value};

pub(crate) fn processes_value(
    snapshot: &SystemSnapshot,
    sort: ProcessSortBy,
    descending: bool,
    filter: &str,
    limit: usize,
) -> Value {
    let selected = select_processes(snapshot, sort, descending, filter, limit);
    let details: HashMap<u32, &ProcessDetails> = snapshot
        .details
        .processes
        .iter()
        .map(|details| (details.pid, details))
        .collect();
    json!({
        "schema": 1,
        "kind": "processes",
        "count": selected.len(),
        "processes": selected
            .iter()
            .map(|process| process_value(process, details.get(&process.pid).copied()))
            .collect::<Vec<_>>(),
    })
}

fn process_value(process: &ProcessInfo, details: Option<&ProcessDetails>) -> Value {
    json!({
        "pid": process.pid,
        "name": process.name,
        "cpu_percent": finite(process.cpu_usage),
        "memory_bytes": process.memory,
        "user_id": process.user_id,
        "state": process.state,
        "cmd": process.cmd,
        "exe_path": process.exe_path,
        "parent_pid": process.parent_pid,
        "start_time_epoch": process.start_time,
        "run_time_seconds": process.run_time,
        "thread_count": process.thread_count,
        "open_files": process.open_files,
        "session_id": process.session_id,
        "io_read_bytes": details.map(|details| details.io_read_bytes),
        "io_write_bytes": details.map(|details| details.io_write_bytes),
        "read_syscalls": details.map(|details| details.read_syscalls),
        "write_syscalls": details.map(|details| details.write_syscalls),
        "priority": details.and_then(|details| details.priority),
        "nice": details.and_then(|details| details.nice),
        "affinity": details.and_then(|details| details.affinity.clone()),
        "security_context": details.and_then(|details| details.security_context.clone()),
        "cgroup_memory_total_bytes": details.and_then(|details| details.cgroup_memory_total),
        "cgroup_memory_rss_bytes": details.and_then(|details| details.cgroup_memory_rss),
        "network_rx_bytes": details.and_then(|details| details.network_rx_bytes),
        "network_tx_bytes": details.and_then(|details| details.network_tx_bytes),
        "thread_kind": details.and_then(|details| details.thread_kind.clone()),
        "open_files_list": details.map(|details| details.open_files.clone()).unwrap_or_default(),
        "namespaces": details.map(|details| details.namespaces.clone()).unwrap_or_default(),
    })
}
