//! Sample process-row constructor.

use xtop_addon_api::model::ProcessInfo;

/// One fully populated process row (the kernel populates every field).
pub fn process(pid: u32, cpu_usage: f64) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: format!("proc-{pid}"),
        cpu_usage,
        memory: 64 * 1024 * 1024,
        user_id: Some("1000".into()),
        state: "running".into(),
        cmd: format!("proc-{pid}"),
        exe_path: Some(format!("/usr/bin/proc-{pid}")),
        parent_pid: Some(1),
        cmd_full: vec![format!("proc-{pid}")],
        start_time: 0,
        run_time: 60,
        effective_user_id: Some("1000".into()),
        group_id: Some("1000".into()),
        cwd: Some("/".into()),
        thread_count: 2,
        open_files: 3,
        open_files_limit: 1024,
        disk_total_read_bytes: 0,
        disk_total_write_bytes: 0,
        environ: Vec::new(),
        session_id: Some(1),
    }
}
