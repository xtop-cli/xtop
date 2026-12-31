//! Memory and pressure JSON sections.

use crate::cli::format::finite;
use serde_json::{json, Value};
use xtop_addon_api::model::{MemoryDetails, PressureSample, SystemSnapshot};

pub(super) fn memory_value(snapshot: &SystemSnapshot) -> Value {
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
