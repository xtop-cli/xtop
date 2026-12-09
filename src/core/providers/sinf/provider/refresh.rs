//! Per-tick refresh orchestration.

use super::construct::refresh_kind;
use super::SinfProvider;
use sinf::system::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use std::time::Instant;

impl SinfProvider {
    pub(super) fn refresh_impl(&mut self) {
        let elapsed = self.last_refresh.elapsed().as_secs_f64();
        self.sys.refresh_specifics(refresh_kind(false));
        let pids = top_process_pids(&self.sys, self.max_processes);
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            false,
            ProcessRefreshKind::nothing().with_tasks(),
        );
        self.disks.refresh(true);
        self.networks.refresh(true);
        self.components.refresh(true);
        self.gpus.refresh(true);
        self.refresh_slow_probes();
        self.cpu_details = self.sys.cpu_details();
        self.memory_details = self.sys.memory_details();
        self.refresh_disk_details();
        self.update_rates(elapsed);
        self.cached_sys_info.package_power_w = self.cpu_details.power_watts.map(f64::from);
        self.last_refresh = Instant::now();
    }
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
