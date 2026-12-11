//! Battery and GPU output.

use crate::cli::format::format_bytes;
use crate::core::plugin_contract::model::SystemSnapshot;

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
        println!(
            "gpu: {} {:.1}% {:.1} C {} / {}",
            gpu.name,
            gpu.usage,
            gpu.temperature,
            format_bytes(gpu.memory_used),
            format_bytes(gpu.memory_total)
        );
    }
}
