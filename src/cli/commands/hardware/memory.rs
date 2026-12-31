//! RAM module output.

use crate::cli::format::format_bytes;

use super::format::{option, something_or};

pub(super) fn print_memory(hardware: &sinf::hardware::Hardware) {
    if hardware.memory_devices.is_empty() {
        return;
    }
    let total: u64 = hardware
        .memory_devices
        .iter()
        .filter_map(|module| module.size_bytes)
        .sum();
    println!(
        "RAM: {} module(s), {}",
        hardware.memory_devices.len(),
        format_bytes(total)
    );
    for module in &hardware.memory_devices {
        println!(
            "  {} {} {} {}",
            option(&module.locator),
            something_or(module.size_bytes.map(format_bytes), "?"),
            something_or(module.speed_mts.map(|speed| format!("{speed} MT/s")), "?"),
            option(&module.memory_type)
        );
    }
}
