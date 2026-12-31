use xtop_addon_api::model::ProcessInfo;
use xtop_addon_api::widget as c;

pub(super) fn processes_to_contract(processes: &[&ProcessInfo]) -> Vec<c::Process> {
    processes
        .iter()
        .map(|p| c::Process {
            pid: p.pid,
            name: p.name.clone(),
            cpu_usage: p.cpu_usage,
            memory: p.memory,
            user_id: p.user_id.clone(),
            state: p.state.clone(),
            cmd: p.cmd.clone(),
            exe_path: p.exe_path.clone(),
            parent_pid: p.parent_pid,
            cmd_full: p.cmd_full.clone(),
            start_time: p.start_time,
            run_time: p.run_time,
            effective_user_id: p.effective_user_id.clone(),
            group_id: p.group_id.clone(),
            cwd: p.cwd.clone(),
            thread_count: p.thread_count,
            open_files: p.open_files,
            open_files_limit: p.open_files_limit,
            disk_total_read_bytes: p.disk_total_read_bytes,
            disk_total_write_bytes: p.disk_total_write_bytes,
            session_id: p.session_id,
        })
        .collect()
}
