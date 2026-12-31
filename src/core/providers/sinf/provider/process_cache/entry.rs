//! Cached static fields of one process row.

use crate::core::providers::sinf::platform::{self, read_process_user_id};
use sinf::system::Process;
use xtop_addon_api::model::ProcessInfo;

pub(super) struct Entry {
    pub(super) start_time: u64,
    name: String,
    cmd: String,
    cmd_full: Vec<String>,
    exe_path: Option<String>,
    user_id: Option<String>,
    effective_user_id: Option<String>,
    group_id: Option<String>,
    cwd: Option<String>,
    environ: Vec<String>,
    open_files_limit: u64,
    session_id: Option<u32>,
}

impl Entry {
    pub(super) fn capture(process: &Process) -> Self {
        Self {
            start_time: process.start_time(),
            name: process.name().to_string_lossy().to_string(),
            cmd: process
                .cmd()
                .first()
                .map(|arg| arg.to_string_lossy().to_string())
                .unwrap_or_default(),
            cmd_full: process
                .cmd()
                .iter()
                .map(|arg| arg.to_string_lossy().to_string())
                .collect(),
            exe_path: process.exe().map(|exe| exe.to_string_lossy().to_string()),
            user_id: read_process_user_id(process),
            effective_user_id: process.effective_user_id().map(|uid| uid.to_string()),
            group_id: process.group_id().map(|gid| gid.to_string()),
            cwd: process.cwd().map(|cwd| cwd.to_string_lossy().to_string()),
            environ: process
                .environ()
                .iter()
                .map(|value| value.to_string_lossy().to_string())
                .collect(),
            open_files_limit: process.open_files_limit().unwrap_or(0) as u64,
            session_id: process.session_id().map(|session| session.as_u32()),
        }
    }

    pub(super) fn row(&self, pid: u32, process: &Process, now: u64) -> ProcessInfo {
        ProcessInfo {
            pid,
            name: self.name.clone(),
            cpu_usage: process.cpu_usage() as f64,
            memory: process.memory(),
            user_id: self.user_id.clone(),
            state: if platform::process_state_supported() {
                format!("{:?}", process.status())
            } else {
                String::new()
            },
            cmd: self.cmd.clone(),
            exe_path: self.exe_path.clone(),
            parent_pid: process.parent().map(|parent| parent.as_u32()),
            cmd_full: self.cmd_full.clone(),
            start_time: self.start_time,
            run_time: platform::run_time(now, self.start_time),
            effective_user_id: self.effective_user_id.clone(),
            group_id: self.group_id.clone(),
            cwd: self.cwd.clone(),
            thread_count: platform::thread_count(process),
            open_files: process.open_files().unwrap_or(0) as u64,
            open_files_limit: self.open_files_limit,
            disk_total_read_bytes: process.disk_usage().total_read_bytes,
            disk_total_write_bytes: process.disk_usage().total_written_bytes,
            environ: self.environ.clone(),
            session_id: self.session_id,
        }
    }
}
