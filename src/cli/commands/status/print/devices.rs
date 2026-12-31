//! Battery and GPU output.

use crate::cli::format::format_bytes;
use xtop_addon_api::model::SystemSnapshot;

pub(super) fn print_batteries(snapshot: &SystemSnapshot) {
    for battery in &snapshot.batteries {
        println!(
            "battery: {} {:.1}% ({})",
            battery.name, battery.percentage, battery.state
        );
    }
}

pub(super) fn print_gpus(snapshot: &SystemSnapshot) {
    for gpu in &snapshot.gpus {
        let usage = if gpu.usage.is_finite() {
            format!("{:.1}%", gpu.usage)
        } else {
            "n/a".to_string()
        };
        let temp = if gpu.temperature.is_finite() {
            format!("{:.1} C", gpu.temperature)
        } else {
            "n/a".to_string()
        };
        println!(
            "gpu: {} {} {} {} / {}",
            gpu.name,
            usage,
            temp,
            format_bytes(gpu.memory_used),
            format_bytes(gpu.memory_total)
        );
    }
}
