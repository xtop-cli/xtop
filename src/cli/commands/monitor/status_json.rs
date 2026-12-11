//! JSON encoding for one `xtop status` snapshot.

use crate::cli::format::finite;
use crate::core::plugin_contract::model::{
    MemoryDetails, PressureSample, SystemInfo, SystemSnapshot,
};
use serde_json::{json, Value};

use super::report::average_cpu;

pub(crate) fn status_value(snapshot: &SystemSnapshot, info: &SystemInfo) -> Value {
    let cores: Vec<Value> = snapshot
        .cpus
        .iter()
        .map(|cpu| {
            json!({
                "id": cpu.cpu_id,
                "name": cpu.name,
                "usage_percent": finite(cpu.usage),
                "frequency_mhz": cpu.frequency,
                "governor": cpu.governor,
                "temperature_c": cpu.temp_c.filter(|t| t.is_finite()),
            })
        })
        .collect();

    json!({
        "schema": 1,
        "kind": "status",
        "host": {
            "hostname": info.hostname,
            "os": info.os_version,
            "kernel": info.kernel,
            "desktop_env": info.desktop_env,
            "shell": info.shell,
            "cpu_model": info.cpu_model,
            "package_power_w": info.package_power_w.filter(|v| v.is_finite()),
        },
        "cpu": {
            "usage_percent": finite(average_cpu(snapshot)),
            "temperature_c": if snapshot.cpu_temp > 0.0 { Some(snapshot.cpu_temp) } else { None },
            "cores": cores,
        },
        "memory": memory_value(snapshot),
        "swap": swap_value(snapshot),
        "load": {
            "one": finite(snapshot.load_avg.one),
            "five": finite(snapshot.load_avg.five),
            "fifteen": finite(snapshot.load_avg.fifteen),
        },
        "uptime_seconds": snapshot.uptime,
        "disks": snapshot.disks.iter().map(|disk| {
            let details = snapshot
                .details
                .disks
                .iter()
                .find(|details| details.mount_point == disk.mount_point);
            json!({
                "mount_point": disk.mount_point,
                "file_system": disk.file_system,
                "mount_options": disk.mount_options,
                "total_bytes": disk.total_space,
                "used_bytes": disk.used_space,
                "available_bytes": disk.available_space,
                "percent": finite(disk.percent),
                "kind": details.map(|details| details.kind.clone()),
                "inodes_total": details.and_then(|details| details.inodes_total),
                "inodes_free": details.and_then(|details| details.inodes_free),
                "inodes_percent": details.and_then(|details| details.inodes_percent).map(finite),
                "health": details.and_then(|details| details.health.as_ref()).map(disk_health_value),
                "partitions": details.map(|details| details.partitions.iter().map(|partition| json!({
                    "name": partition.name,
                    "device": partition.device,
                    "parent": partition.parent,
                    "number": partition.number,
                    "size_bytes": partition.size_bytes,
                    "read_only": partition.read_only,
                    "mount_point": partition.mount_point,
                    "file_system": partition.file_system,
                    "mount_options": partition.mount_options,
                })).collect::<Vec<_>>()).unwrap_or_default(),
            })
        }).collect::<Vec<_>>(),
        "disk_io": snapshot.disk_io.iter().map(|disk| json!({
            "name": disk.name,
            "read_bytes": disk.read_bytes,
            "write_bytes": disk.write_bytes,
            "read_bytes_per_second": finite(disk.read_speed),
            "write_bytes_per_second": finite(disk.write_speed),
        })).collect::<Vec<_>>(),
        "networks": snapshot.networks.iter().map(|net| {
            let details = snapshot
                .details
                .networks
                .iter()
                .find(|details| details.name == net.name);
            json!({
                "name": net.name,
                "received_bytes": net.received,
                "transmitted_bytes": net.transmitted,
                "rx_bytes_per_second": finite(net.rx_speed),
                "tx_bytes_per_second": finite(net.tx_speed),
                "ip": net.ip,
                "mac": details.map(|details| details.mac.clone()),
                "wireless": details.and_then(|details| details.wireless.as_ref()).map(|wireless| json!({
                    "ssid": wireless.ssid,
                    "signal_dbm": wireless.signal_dbm,
                    "link_quality": wireless.link_quality,
                    "frequency_mhz": wireless.frequency_mhz,
                })),
            })
        }).collect::<Vec<_>>(),
        "routes": snapshot.details.routes.iter().map(|route| json!({
            "destination": route.destination,
            "gateway": route.gateway,
            "interface": route.interface,
            "metric": route.metric,
            "prefix_length": route.prefix_length,
            "flags": route.flags,
        })).collect::<Vec<_>>(),
        "dns_servers": snapshot.details.dns_servers,
        "batteries": snapshot.batteries.iter().map(|battery| json!({
            "name": battery.name,
            "percent": finite(battery.percentage as f64),
            "state": battery.state,
            "time_to_full_seconds": battery.time_to_full,
            "time_to_empty_seconds": battery.time_to_empty,
            "health": finite(battery.health as f64),
            "cycle_count": battery.cycle_count,
        })).collect::<Vec<_>>(),
        "gpus": snapshot.gpus.iter().map(|gpu| json!({
            "name": gpu.name,
            "usage_percent": finite(gpu.usage),
            "temperature_c": finite(gpu.temperature as f64),
            "memory_total_bytes": gpu.memory_total,
            "memory_used_bytes": gpu.memory_used,
        })).collect::<Vec<_>>(),
    })
}

fn memory_value(snapshot: &SystemSnapshot) -> Value {
    let details = snapshot.details.memory.as_ref();
    json!({
        "total_bytes": snapshot.memory.total,
        "used_bytes": snapshot.memory.used,
        "available_bytes": snapshot.memory.available,
        "free_bytes": snapshot.memory.free,
        "percent": finite(snapshot.memory.percent),
        "buffers_bytes": details.map(|details| details.buffers),
        "cached_bytes": details.map(|details| details.cached),
        "shared_bytes": details.map(|details| details.shared),
        "slab_reclaimable_bytes": details.map(|details| details.slab_reclaimable),
        "pressure": details.and_then(memory_pressure_value),
        "zram": details.map(|details| details.zram.iter().map(|zram| json!({
            "name": zram.name,
            "disk_size_bytes": zram.disk_size,
            "orig_data_size_bytes": zram.orig_data_size,
            "compr_data_size_bytes": zram.compr_data_size,
            "mem_used_bytes": zram.mem_used,
            "algorithm": zram.algorithm,
        })).collect::<Vec<_>>()).unwrap_or_default(),
        "numa_nodes": details.map(|details| details.numa_nodes),
    })
}

fn memory_pressure_value(details: &MemoryDetails) -> Option<Value> {
    if details.cpu_pressure.is_none()
        && details.memory_pressure.is_none()
        && details.io_pressure.is_none()
    {
        return None;
    }
    Some(json!({
        "cpu": details.cpu_pressure.map(pressure_value),
        "memory": details.memory_pressure.map(pressure_value),
        "io": details.io_pressure.map(pressure_value),
    }))
}

fn pressure_value(pressure: PressureSample) -> Value {
    json!({
        "avg10": finite(pressure.avg10 as f64),
        "avg60": finite(pressure.avg60 as f64),
        "avg300": finite(pressure.avg300 as f64),
    })
}

fn disk_health_value(health: &crate::core::plugin_contract::model::DiskHealthInfo) -> Value {
    json!({
        "healthy": health.healthy,
        "temperature_c": health.temperature_c,
        "wear_level_percent": health.wear_level_percent,
        "power_on_hours": health.power_on_hours,
        "reallocated_sectors": health.reallocated_sectors,
        "pending_sectors": health.pending_sectors,
        "media_errors": health.media_errors,
        "model": health.model,
        "serial": health.serial,
        "firmware": health.firmware,
    })
}

fn swap_value(snapshot: &SystemSnapshot) -> Value {
    json!({
        "total_bytes": snapshot.swap.total,
        "used_bytes": snapshot.swap.used,
        "free_bytes": snapshot.swap.free,
        "percent": finite(snapshot.swap.percent),
    })
}
