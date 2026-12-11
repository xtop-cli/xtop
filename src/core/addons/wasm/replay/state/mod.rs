//! Build the serializable
//! [`State`](crate::core::addons::contract::widget::State) a guest receives
//! from the kernel's plugin view ([`PluginContext`]).

pub mod context;
pub mod details;
pub mod snapshot;

pub use context::state_from_context;

#[cfg(test)]
mod tests {
    use crate::core::plugin_contract::model::{SystemDetails, SystemSnapshot};

    /// Compile-time drift guard: destructuring without `..` fails to compile
    /// when `core::plugin_contract` gains a field. That forces the snapshot →
    /// contract conversion below (and the guest contract) to be reviewed in
    /// the same change instead of silently dropping new data.
    fn destructure_snapshot(snapshot: &SystemSnapshot) {
        let SystemSnapshot {
            cpus,
            memory,
            swap,
            disks,
            networks,
            processes,
            load_avg,
            uptime,
            cpu_temp,
            disk_io,
            batteries,
            gpus,
            sys_info,
            details,
        } = snapshot;
        let _ = (
            cpus, memory, swap, disks, networks, processes, load_avg, uptime, cpu_temp, disk_io,
            batteries, gpus, sys_info, details,
        );
    }

    /// Same drift guard for the extended `SystemDetails` graph.
    fn destructure_details(details: &SystemDetails) {
        let SystemDetails {
            memory,
            disks,
            networks,
            processes,
            routes,
            dns_servers,
        } = details;
        let _ = (memory, disks, networks, processes, routes, dns_servers);
    }

    #[test]
    fn api_model_is_mapped_exhaustively() {
        destructure_snapshot(&SystemSnapshot::default());
        destructure_details(&SystemDetails::default());
    }
}
