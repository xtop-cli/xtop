use xtop_addon_api::model::{ProcessInfo, SystemSnapshot};
use xtop_addon_api::widget as c;

use super::super::details::details_to_contract;
use super::devices::{batteries_to_contract, gpus_to_contract};
use super::networking::networks_to_contract;
use super::processes::processes_to_contract;
use super::resources::{cpus_to_contract, load_to_contract, memory_to_contract, swap_to_contract};
use super::storage::{disk_io_to_contract, disks_to_contract};
use super::system_info::system_info_to_contract;

/// Convert the kernel's data model into the serializable contract snapshot.
///
/// Processes are sorted by CPU usage (descending) before being truncated to
/// `max_processes`, so a widget that only needs "the top N" gets the useful
/// ones regardless of provider order.
pub fn snapshot_to_contract(snapshot: &SystemSnapshot, max_processes: usize) -> c::Snapshot {
    let mut processes: Vec<&ProcessInfo> = snapshot.processes.iter().collect();
    processes.sort_by(|a, b| b.cpu_usage.total_cmp(&a.cpu_usage));
    processes.truncate(max_processes);

    c::Snapshot {
        cpus: cpus_to_contract(&snapshot.cpus),
        memory: memory_to_contract(&snapshot.memory),
        swap: swap_to_contract(&snapshot.swap),
        disks: disks_to_contract(&snapshot.disks),
        networks: networks_to_contract(&snapshot.networks),
        processes: processes_to_contract(&processes),
        load: load_to_contract(&snapshot.load_avg),
        uptime: snapshot.uptime,
        cpu_temp: snapshot.cpu_temp,
        disk_io: disk_io_to_contract(&snapshot.disk_io),
        batteries: batteries_to_contract(&snapshot.batteries),
        gpus: gpus_to_contract(&snapshot.gpus),
        sys: system_info_to_contract(&snapshot.sys_info),
        details: details_to_contract(&snapshot.details),
    }
}
