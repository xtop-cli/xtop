//! Full summary rendering for `xtop status`.

use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

use super::cpu::print_cpu;
use super::devices::{print_batteries, print_gpus};
use super::host::{print_cpu_model, print_host, print_load, print_uptime};
use super::memory::{print_memory, print_swap};
use super::network::print_networks;
use super::storage::{print_disk_io, print_disks};

pub(crate) fn print_status(snapshot: &SystemSnapshot, info: &SystemInfo) {
    print_host(info);
    print_cpu_model(info);
    print_cpu(snapshot);
    print_memory(snapshot);
    print_swap(snapshot);
    print_load(snapshot);
    print_uptime(snapshot);
    print_disks(snapshot);
    print_disk_io(snapshot);
    print_networks(snapshot);
    print_batteries(snapshot);
    print_gpus(snapshot);
}
