//! Battery and GPU JSON sections.

use crate::cli::format::{finite, finite_or_null};
use serde_json::{json, Value};
use xtop_addon_api::model::SystemSnapshot;

pub(super) fn batteries_value(snapshot: &SystemSnapshot) -> Vec<Value> {
    snapshot
        .batteries
        .iter()
        .map(|battery| {
            json!({
                "name": battery.name,
                "percent": finite(battery.percentage as f64),
                "state": battery.state,
                "time_to_full_seconds": battery.time_to_full,
                "time_to_empty_seconds": battery.time_to_empty,
                "health": finite(battery.health as f64),
                "cycle_count": battery.cycle_count,
            })
        })
        .collect()
}

pub(super) fn gpus_value(snapshot: &SystemSnapshot) -> Vec<Value> {
    snapshot
        .gpus
        .iter()
        .map(|gpu| {
            json!({
                "name": gpu.name,
                "usage_percent": finite_or_null(gpu.usage),
                "temperature_c": finite_or_null(gpu.temperature as f64),
                "memory_total_bytes": gpu.memory_total,
                "memory_used_bytes": gpu.memory_used,
            })
        })
        .collect()
}
