//! Provider construction and slow disk detail refresh.

use super::super::platform;
use super::details;
use super::refresh::{refresh_kind, refresh_top_tasks};
use super::system_info::initial_system_info;
use super::{SinfProvider, DEFAULT_MAX_PROCESSES, DISK_DETAILS_INTERVAL};
use sinf::component::Components;
use sinf::disk::Disks;
use sinf::gpu::Gpus;
use sinf::network::Networks;
use sinf::system::System;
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
        let gpu_details = gpu_details_enabled() || platform::gpu_refresh_by_default();
        let mut sys = System::new_with_specifics(refresh_kind(false))?;
        refresh_top_tasks(&mut sys, max_processes);
        let io_started = Instant::now();
        let disks = Disks::new_with_refreshed_list()?;
        let networks = Networks::new_with_refreshed_list()?;
        let components = Components::new_with_refreshed_list()?;
        let gpus = if gpu_details {
            Gpus::new_with_refreshed_list()?
        } else {
            Gpus::new_with_refreshed_names()?
        };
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
            gpu_details,
            last_disk_details: Instant::now(),
            last_components: Some(Instant::now()),
            last_tasks: Some(io_started),
            last_cpu_details: Some(Instant::now()),
            last_batteries: None,
            last_mount_options: None,
            last_fallback_gpus: None,
            net_rx_speed: HashMap::new(),
            net_tx_speed: HashMap::new(),
            disk_read_speed: HashMap::new(),
            disk_write_speed: HashMap::new(),
            last_refresh: io_started,
            cached_sys_info: info,
            max_processes,
            process_cache: std::cell::RefCell::new(super::process_cache::ProcessCache::new()),
            detail_cache: std::cell::RefCell::new(details::DetailCache::new()),
            network_meta: details::NetworkMetaCache::new(),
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

/// Opt-in full GPU usage/memory collection (Vulkan/NVML); default is fast
/// PCI/name-only enumeration so startup stays low-latency and low-memory.
/// Windows has no name-only path, so the full refresh runs there by default.
pub(super) fn gpu_details_enabled() -> bool {
    std::env::var("XTOP_GPU_DETAILS").is_ok_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}
