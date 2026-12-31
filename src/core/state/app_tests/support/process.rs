use xtop_addon_api::model::ProcessInfo;

/// Minimal `ProcessInfo` for sorting tests.
pub(crate) fn proc(pid: u32, name: &str, cpu_usage: f64, memory: u64) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: name.to_string(),
        cpu_usage,
        memory,
        user_id: None,
        state: "running".into(),
        cmd: name.to_string(),
        exe_path: None,
        parent_pid: None,
        cmd_full: Vec::new(),
        start_time: 0,
        run_time: 0,
        effective_user_id: None,
        group_id: None,
        cwd: None,
        thread_count: 1,
        open_files: 0,
        open_files_limit: 0,
        disk_total_read_bytes: 0,
        disk_total_write_bytes: 0,
        environ: Vec::new(),
        session_id: None,
    }
}
