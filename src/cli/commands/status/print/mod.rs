//! Human-readable `xtop status` rendering, split by section group.

use crate::core::plugin_contract::model::{SystemInfo, SystemSnapshot};

use super::section::StatusSection;

mod cpu;
mod devices;
mod host;
mod memory;
mod network;
mod storage;

use cpu::{print_cpu, print_cpu_cores};
use devices::{print_batteries, print_gpus};
use host::{print_cpu_model, print_host, print_host_section, print_load, print_uptime};
use memory::{print_memory, print_memory_section, print_swap};
use network::{print_dns, print_networks, print_routes};
use storage::{print_disk_io, print_disks};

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

pub(crate) fn print_status_section(
    snapshot: &SystemSnapshot,
    info: &SystemInfo,
    section: StatusSection,
) {
    match section {
        StatusSection::Summary => print_status(snapshot, info),
        StatusSection::Host => print_host_section(info),
        StatusSection::Cpu => {
            print_cpu_model(info);
            print_cpu(snapshot);
            print_cpu_cores(snapshot);
        }
        StatusSection::Memory => print_memory_section(snapshot),
        StatusSection::Swap => print_swap(snapshot),
        StatusSection::Load => print_load(snapshot),
        StatusSection::Uptime => print_uptime(snapshot),
        StatusSection::Disks => {
            if snapshot.disks.is_empty() {
                println!("disks: none");
            } else {
                print_disks(snapshot);
            }
        }
        StatusSection::DiskIo => {
            if snapshot.disk_io.is_empty() {
                println!("disk_io: none");
            } else {
                print_disk_io(snapshot);
            }
        }
        StatusSection::Network => {
            if snapshot.networks.is_empty() {
                println!("network: none");
            } else {
                print_networks(snapshot);
            }
        }
        StatusSection::Battery => {
            if snapshot.batteries.is_empty() {
                println!("battery: none");
            } else {
                print_batteries(snapshot);
            }
        }
        StatusSection::Gpu => {
            if snapshot.gpus.is_empty() {
                println!("gpu: none");
            } else {
                print_gpus(snapshot);
            }
        }
        StatusSection::Routes => {
            if snapshot.details.routes.is_empty() {
                println!("routes: none");
            } else {
                print_routes(snapshot);
            }
        }
        StatusSection::Dns => {
            if snapshot.details.dns_servers.is_empty() {
                println!("dns: none");
            } else {
                print_dns(snapshot);
            }
        }
    }
}
