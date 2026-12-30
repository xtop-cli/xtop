use xtop_addon_api::widget as c;

use super::disks::disks_to_contract;
use super::memory::memory_to_contract;
use super::networking::{networks_to_contract, routes_to_contract};
use super::processes::processes_to_contract;

pub(crate) fn details_to_contract(details: &xtop_addon_api::model::SystemDetails) -> c::Details {
    c::Details {
        memory: details.memory.as_ref().map(memory_to_contract),
        disks: disks_to_contract(&details.disks),
        networks: networks_to_contract(&details.networks),
        processes: processes_to_contract(&details.processes),
        routes: routes_to_contract(&details.routes),
        dns_servers: details.dns_servers.clone(),
    }
}
