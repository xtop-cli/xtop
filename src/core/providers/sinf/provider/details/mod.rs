//! Mapping from `sinf` extended data to the shared xtop data model.

mod common;
mod disk_usage;
mod disks;
mod memory;
mod networks;
mod processes;
#[cfg(test)]
mod tests;

pub(super) use common::{
    MAX_DETAILED_NET_PROCESSES, MAX_DETAILED_OPEN_FILE_PROCESSES, MAX_DETAILED_PROCESSES,
};
pub(super) use disk_usage::{collect_disk_details, refresh_disk_usage};
pub(super) use memory::map_memory;
pub(super) use networks::{collect_dns_servers, collect_network_details, collect_routes};
pub(super) use processes::collect_process_details;
