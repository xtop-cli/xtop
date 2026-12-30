//! SystemSnapshot assembly.

pub(crate) mod cpus;
mod disk_io;
pub(crate) mod disks;
pub(crate) mod gpu;
mod memory;
pub(crate) mod networks;
mod processes;

use super::details;
use super::SinfProvider;
use sinf::system::System;
use xtop_addon_api::model::*;

impl SinfProvider {
    pub(super) fn build_snapshot(&self) -> SystemSnapshot {
        let cpus = cpus::cpus(self);
        let (memory, swap) = memory::memory(self);
        let disks = disks::disks(self);
        let networks = networks::networks(self);
        let (processes, process_details) = processes::processes(self);
        let mut max_temp = self.cpu_details.temperature_celsius.unwrap_or(0.0);
        for component in &self.components {
            if let Some(temp) = component.temperature() {
                if temp > max_temp {
                    max_temp = temp;
                }
            }
        }
        let load = System::load_average().unwrap_or_default();
        let uptime = System::uptime().unwrap_or_default();
        SystemSnapshot {
            cpu_temp: max_temp as f64,
            cpus,
            memory,
            swap,
            disks,
            networks,
            processes,
            load_avg: LoadAvg {
                one: load.one,
                five: load.five,
                fifteen: load.fifteen,
            },
            uptime,
            disk_io: self.disk_io_inner(),
            batteries: self.batteries.clone(),
            gpus: self.gpu_info_inner(),
            sys_info: self.cached_sys_info.clone(),
            details: SystemDetails {
                memory: details::map_memory(&self.memory_details),
                disks: self.disk_details.clone(),
                networks: details::collect_network_details(&self.networks),
                processes: process_details,
                routes: details::collect_routes(&self.networks),
                dns_servers: details::collect_dns_servers(&self.networks),
            },
        }
    }
}
