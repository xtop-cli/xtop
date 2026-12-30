//! CPU JSON section.

use crate::cli::format::finite;
use serde_json::{json, Value};
use xtop_addon_api::model::SystemSnapshot;

use super::super::report::average_cpu;

pub(super) fn cpu_value(snapshot: &SystemSnapshot) -> Value {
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
        "usage_percent": finite(average_cpu(snapshot)),
        "temperature_c": if snapshot.cpu_temp > 0.0 { Some(snapshot.cpu_temp) } else { None },
        "cores": cores,
    })
}
