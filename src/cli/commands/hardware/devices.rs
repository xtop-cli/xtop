//! PCI, display, storage, battery, sensor and network output.

use crate::cli::format::format_bytes;

use super::format::{option, sensor_unit, something_or};

pub(super) fn print_devices(hardware: &sinf::hardware::Hardware) {
    println!(
        "PCI: {} device(s), USB: {} device(s), displays: {}",
        hardware.pci_devices.len(),
        hardware.usb_devices.len(),
        hardware.displays.len()
    );
    for display in &hardware.displays {
        println!(
            "  display {} {} {}",
            display.name,
            option(&display.manufacturer),
            option(&display.model)
        );
    }
    for storage in &hardware.storage_devices {
        println!(
            "  storage {} {} {}",
            storage.name,
            option(&storage.model),
            format_bytes(storage.size_bytes)
        );
    }
    for battery in &hardware.batteries {
        let energy_full = battery
            .energy_full
            .map(|uwh| format!("{:.1} Wh", uwh as f64 / 1_000_000.0))
            .unwrap_or_else(|| "?".to_string());
        println!(
            "  battery {} {} {}",
            battery.name,
            something_or(battery.capacity.map(|value| format!("{value:.0}%")), "?"),
            energy_full
        );
    }
    for sensor in &hardware.sensors {
        println!(
            "  sensor {} {} = {:.2}{}",
            sensor.device,
            sensor.label,
            sensor.value,
            sensor_unit(sensor.kind)
        );
    }
    for network in &hardware.network_devices {
        println!(
            "  net {} driver {} wireless {}",
            network.name,
            option(&network.driver),
            if network.is_wireless { "yes" } else { "no" }
        );
    }
}
