//! Focused-section rendering for `xtop status`.

use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

use super::super::section::StatusSection;
use super::cpu::{print_cpu, print_cpu_cores};
use super::devices::{print_batteries, print_gpus};
use super::host::{print_cpu_model, print_host_section, print_load, print_uptime};
use super::memory::{print_memory_section, print_swap};
use super::network::{print_dns, print_networks, print_routes};
use super::storage::{print_disk_io, print_disks};
use super::summary::print_status;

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
