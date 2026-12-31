//! Mapping from `sinf` extended data to the shared xtop data model.

mod batch;
mod common;
mod detail_cache;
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
pub(crate) use detail_cache::DetailCache;
pub(crate) use disk_usage::collect_disk_details;
pub(super) use disk_usage::refresh_disk_usage;
pub(crate) use memory::map_memory;
pub(crate) use networks::NetworkMetaCache;
pub(crate) use networks::{collect_dns_servers, collect_network_details, collect_routes};
