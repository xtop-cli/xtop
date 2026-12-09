//! Provider construction and slow disk detail refresh.

use super::details;
use super::system_info::initial_system_info;
use super::{SinfProvider, DEFAULT_MAX_PROCESSES, DISK_DETAILS_INTERVAL};
use sinf::component::Components;
use sinf::disk::Disks;
use sinf::gpu::Gpus;
use sinf::network::Networks;
use sinf::system::{CpuRefreshKind, MemoryRefreshKind, ProcessRefreshKind, RefreshKind, System};
use std::collections::HashMap;
use std::time::Instant;

impl SinfProvider {
    pub fn new() -> Self {
        Self::try_new().expect("sinf: failed to initialize the provider")
    }

    pub fn try_new() -> Result<Self, sinf::Error> {
        let max_processes = std::env::var("XTOP_MAX_PROCESSES")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(DEFAULT_MAX_PROCESSES)
            .max(1);
        let sys = System::new_with_specifics(refresh_kind(true))?;
        let disks = Disks::new_with_refreshed_list()?;
        let networks = Networks::new_with_refreshed_list()?;
        let components = Components::new_with_refreshed_list()?;
        let gpus = Gpus::new_with_refreshed_list()?;
        let cpu_details = sys.cpu_details();
        let memory_details = sys.memory_details();
        let disk_details = details::collect_disk_details(&disks);
        let info = initial_system_info(&sys, &cpu_details);
        let mut provider = Self {
            sys,
            disks,
            networks,
            components,
            gpus,
            cpu_details,
            memory_details,
            disk_details,
            batteries: Vec::new(),
            mount_options: HashMap::new(),
            fallback_gpus: Vec::new(),
            last_disk_details: Instant::now(),
            last_batteries: None,
            last_mount_options: None,
            last_fallback_gpus: None,
            net_rx_speed: HashMap::new(),
            net_tx_speed: HashMap::new(),
            disk_read_speed: HashMap::new(),
            disk_write_speed: HashMap::new(),
            last_refresh: Instant::now(),
            cached_sys_info: info,
            max_processes,
        };
        provider.refresh_slow_probes();
        Ok(provider)
    }

    pub(super) fn refresh_disk_details(&mut self) {
        if self.disk_details.is_empty() || self.last_disk_details.elapsed() >= DISK_DETAILS_INTERVAL
        {
            self.disk_details = details::collect_disk_details(&self.disks);
            self.last_disk_details = Instant::now();
        } else {
            details::refresh_disk_usage(&self.disks, &mut self.disk_details);
        }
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
        .with_cpu(CpuRefreshKind::everything())
        .with_memory(MemoryRefreshKind::everything())
        .with_processes(processes)
}
