use sinf::system::{Pid, System};
use xtop_addon_api::model::{ProcessDetails, ProcessInfo};

use super::super::batch::ProcessBatch;
use super::super::common::MAX_OPEN_FILES_PER_PROCESS;
use super::super::processes::collect_one;

fn info(pid: u32) -> ProcessInfo {
    ProcessInfo {
        pid,
        name: String::new(),
        cpu_usage: 0.0,
        memory: 0,
        user_id: None,
        state: String::new(),
        cmd: String::new(),
        exe_path: None,
        parent_pid: None,
        cmd_full: Vec::new(),
        start_time: 0,
        run_time: 0,
        effective_user_id: None,
        group_id: None,
        cwd: None,
        thread_count: 0,
        open_files: 0,
        open_files_limit: 0,
        disk_total_read_bytes: 0,
        disk_total_write_bytes: 0,
        environ: Vec::new(),
        session_id: None,
    }
}

fn missing_pid(sys: &System) -> Pid {
    let max = sys
        .processes()
        .keys()
        .map(|pid| pid.as_u32())
        .max()
        .unwrap_or(0);
    Pid::from_u32(max.saturating_add(1))
}

fn collect_process_details(
    sys: &System,
    procs: &[ProcessInfo],
    max_detailed: usize,
    max_network: usize,
    max_open_files: usize,
) -> Vec<ProcessDetails> {
    let pids: Vec<Pid> = procs
        .iter()
        .take(max_detailed)
        .map(|info| Pid::from_u32(info.pid))
        .collect();
    let pending: Vec<(usize, Pid)> = pids.iter().copied().enumerate().collect();
    let batch = ProcessBatch::collect_pending(sys, &pending, max_network, max_open_files);
    pending
        .iter()
        .filter_map(|&(_, pid)| {
            let process = sys.process(pid)?;
            Some(collect_one(
                process,
                batch.network(pid),
                batch.open_files(pid),
                MAX_OPEN_FILES_PER_PROCESS,
            ))
        })
        .collect()
}

#[test]
fn details_only_include_collected_rows() {
    let sys = System::new_all().expect("sinf system");
    let real = *sys.processes().keys().next().expect("at least one process");
    let missing = missing_pid(&sys);
    assert!(sys.process(missing).is_none(), "missing pid stays unknown");
    let procs = vec![info(real.as_u32()), info(missing.as_u32())];
    let details = collect_process_details(&sys, &procs, 10, 10, 10);
    assert_eq!(details.len(), 1);
    assert_eq!(details[0].pid, real.as_u32());
}

#[test]
fn details_are_bounded_by_the_detailed_budget() {
    let sys = System::new_all().expect("sinf system");
    let procs: Vec<ProcessInfo> = sys
        .processes()
        .keys()
        .map(|pid| info(pid.as_u32()))
        .collect();
    let details = collect_process_details(&sys, &procs, 1, 0, 0);
    assert_eq!(details.len(), procs.len().min(1));
}
