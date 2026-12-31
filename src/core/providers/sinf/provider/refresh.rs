//! Per-tick refresh orchestration.

use super::super::platform;
use super::{SinfProvider, COMPONENTS_INTERVAL, CPU_DETAILS_INTERVAL, TASKS_INTERVAL};
use sinf::system::{
    CpuRefreshKind, MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind,
    System,
};
use std::time::{Duration, Instant};

impl SinfProvider {
    pub(super) fn refresh_impl(&mut self) {
        let elapsed = self.last_refresh.elapsed().as_secs_f64();
        self.sys.refresh_specifics(refresh_kind(false));
        self.disks.refresh(true);
        self.networks.refresh(true);
        self.gpus.refresh(self.gpu_details);
        let now = Instant::now();
        if self
            .last_tasks
            .is_none_or(|last| now.duration_since(last) >= TASKS_INTERVAL)
        {
            refresh_top_tasks(&mut self.sys, self.max_processes);
            self.last_tasks = Some(now);
        }
        if self.last_components.is_none_or(|last| {
            now.duration_since(last) >= platform::components_interval(COMPONENTS_INTERVAL)
        }) {
            self.components.refresh_temperatures();
            self.last_components = Some(now);
        }
        if self.last_cpu_details.is_none_or(|last| {
            now.duration_since(last) >= platform::cpu_details_interval(CPU_DETAILS_INTERVAL)
        }) {
            self.cpu_details = self.sys.cpu_details();
            self.last_cpu_details = Some(now);
        }
        self.refresh_slow_probes();
        self.memory_details = self.sys.memory_details();
        self.refresh_disk_details();
        self.update_rates(elapsed);
        self.cached_sys_info.package_power_w = self.cpu_details.power_watts.map(f64::from);
        self.last_refresh = Instant::now();
    }
}

pub(super) fn refresh_kind(with_tasks: bool) -> RefreshKind {
    let processes = ProcessRefreshKind::everything()
        .without_root()
        .without_gpu_usage()
        .without_gpu_memory();
    let processes = if with_tasks {
        processes.with_tasks()
    } else {
        processes.without_tasks()
    };
    RefreshKind::nothing()
        .with_cpu(cpu_refresh_kind())
        .with_memory(MemoryRefreshKind::everything())
        .with_processes(processes)
}

/// CPU refresh kind for sinf: usage plus names/frequencies; xtop clamps its
/// own tick interval to 100 ms, so honor that floor where sinf supports it.
pub(super) fn cpu_refresh_kind() -> CpuRefreshKind {
    CpuRefreshKind::everything().with_min_interval(Duration::from_millis(100))
}

pub(super) fn refresh_top_tasks(sys: &mut System, max: usize) {
    if !platform::tasks_refresh_needed() {
        return;
    }
    let pids = top_process_pids(sys, max);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&pids),
        false,
        ProcessRefreshKind::nothing().with_tasks(),
    );
}

fn top_process_pids(sys: &System, max: usize) -> Vec<Pid> {
    let mut processes: Vec<(&Pid, f32)> = sys
        .processes()
        .iter()
        .map(|(pid, process)| (pid, process.cpu_usage()))
        .collect();
    processes.sort_by(|a, b| b.1.total_cmp(&a.1));
    processes
        .into_iter()
        .take(max)
        .map(|(pid, _)| *pid)
        .collect()
}
