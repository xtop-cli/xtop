//! Process row mapping.

use crate::core::plugin_contract::model::ProcessInfo;
use crate::core::providers::sinf::platform::read_process_user_id;
use sinf::system::{Pid, Process};

pub(super) fn row(pid: Pid, process: &Process, now: u64) -> ProcessInfo {
    let start = process.start_time();
    ProcessInfo {
        pid: pid.as_u32(),
        name: process.name().to_string_lossy().to_string(),
        cpu_usage: process.cpu_usage() as f64,
        memory: process.memory(),
        user_id: read_process_user_id(process),
        state: format!("{:?}", process.status()),
        cmd: process
            .cmd()
            .first()
            .map(|arg| arg.to_string_lossy().to_string())
            .unwrap_or_default(),
        exe_path: process.exe().map(|exe| exe.to_string_lossy().to_string()),
        parent_pid: process.parent().map(|parent| parent.as_u32()),
        cmd_full: process
            .cmd()
            .iter()
            .map(|arg| arg.to_string_lossy().to_string())
            .collect(),
        start_time: start,
        run_time: now.saturating_sub(start),
        effective_user_id: process.effective_user_id().map(|uid| uid.to_string()),
        group_id: process.group_id().map(|gid| gid.to_string()),
        cwd: process.cwd().map(|cwd| cwd.to_string_lossy().to_string()),
        thread_count: process.tasks().map(|tasks| tasks.len() as u64).unwrap_or(0),
        open_files: process.open_files().unwrap_or(0) as u64,
        open_files_limit: process.open_files_limit().unwrap_or(0) as u64,
        disk_total_read_bytes: process.disk_usage().total_read_bytes,
        disk_total_write_bytes: process.disk_usage().total_written_bytes,
        environ: process
            .environ()
            .iter()
            .map(|value| value.to_string_lossy().to_string())
            .collect(),
        session_id: process.session_id().map(|session| session.as_u32()),
    }
}
