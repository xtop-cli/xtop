//! Kernel `SystemDetails` → contract details conversion.

use crate::core::addons::contract::widget as c;

pub(super) fn pressure_to_contract(
    pressure: &crate::core::plugin_contract::model::PressureSample,
) -> c::PressureSample {
    c::PressureSample {
        avg10: pressure.avg10,
        avg60: pressure.avg60,
        avg300: pressure.avg300,
    }
}

pub(super) fn details_to_contract(
    details: &crate::core::plugin_contract::model::SystemDetails,
) -> c::Details {
    c::Details {
        memory: details.memory.as_ref().map(|memory| c::MemoryDetails {
            buffers: memory.buffers,
            cached: memory.cached,
            shared: memory.shared,
            slab_reclaimable: memory.slab_reclaimable,
            cpu_pressure: memory.cpu_pressure.as_ref().map(pressure_to_contract),
            memory_pressure: memory.memory_pressure.as_ref().map(pressure_to_contract),
            io_pressure: memory.io_pressure.as_ref().map(pressure_to_contract),
            zram: memory
                .zram
                .iter()
                .map(|zram| c::ZramInfo {
                    name: zram.name.clone(),
                    disk_size: zram.disk_size,
                    orig_data_size: zram.orig_data_size,
                    compr_data_size: zram.compr_data_size,
                    mem_used: zram.mem_used,
                    algorithm: zram.algorithm.clone(),
                })
                .collect(),
            numa_nodes: memory.numa_nodes,
        }),
        disks: details
            .disks
            .iter()
            .map(|disk| c::DiskDetails {
                mount_point: disk.mount_point.clone(),
                kind: disk.kind.clone(),
                inodes_total: disk.inodes_total,
                inodes_free: disk.inodes_free,
                inodes_percent: disk.inodes_percent,
                health: disk.health.as_ref().map(|health| c::DiskHealth {
                    healthy: health.healthy,
                    temperature_c: health.temperature_c,
                    wear_level_percent: health.wear_level_percent,
                    power_on_hours: health.power_on_hours,
                    reallocated_sectors: health.reallocated_sectors,
                    pending_sectors: health.pending_sectors,
                    media_errors: health.media_errors,
                    model: health.model.clone(),
                    serial: health.serial.clone(),
                    firmware: health.firmware.clone(),
                }),
                partitions: disk
                    .partitions
                    .iter()
                    .map(|partition| c::Partition {
                        name: partition.name.clone(),
                        device: partition.device.clone(),
                        parent: partition.parent.clone(),
                        number: partition.number,
                        size_bytes: partition.size_bytes,
                        read_only: partition.read_only,
                        mount_point: partition.mount_point.clone(),
                        file_system: partition.file_system.clone(),
                        mount_options: partition.mount_options.clone(),
                    })
                    .collect(),
            })
            .collect(),
        networks: details
            .networks
            .iter()
            .map(|network| c::NetworkDetails {
                name: network.name.clone(),
                mac: network.mac.clone(),
                wireless: network.wireless.as_ref().map(|wireless| c::Wireless {
                    ssid: wireless.ssid.clone(),
                    signal_dbm: wireless.signal_dbm,
                    link_quality: wireless.link_quality,
                    frequency_mhz: wireless.frequency_mhz,
                }),
            })
            .collect(),
        processes: details
            .processes
            .iter()
            .map(|process| c::ProcessDetails {
                pid: process.pid,
                io_read_bytes: process.io_read_bytes,
                io_write_bytes: process.io_write_bytes,
                read_syscalls: process.read_syscalls,
                write_syscalls: process.write_syscalls,
                priority: process.priority,
                nice: process.nice,
                affinity: process.affinity.clone(),
                security_context: process.security_context.clone(),
                cgroup_memory_total: process.cgroup_memory_total,
                cgroup_memory_rss: process.cgroup_memory_rss,
                network_rx_bytes: process.network_rx_bytes,
                network_tx_bytes: process.network_tx_bytes,
                thread_kind: process.thread_kind.clone(),
                open_files: process.open_files.clone(),
                namespaces: process.namespaces.clone(),
            })
            .collect(),
        routes: details
            .routes
            .iter()
            .map(|route| c::Route {
                destination: route.destination.clone(),
                gateway: route.gateway.clone(),
                interface: route.interface.clone(),
                metric: route.metric,
                prefix_length: route.prefix_length,
                flags: route.flags,
            })
            .collect(),
        dns_servers: details.dns_servers.clone(),
    }
}
