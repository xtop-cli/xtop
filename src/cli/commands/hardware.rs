//! `xtop hardware`: one-shot hardware inventory (BIOS, board, RAM, PCI/USB,
//! sensors, displays, storage, batteries and network devices).
//!
//! The inventory comes from `sinf::hardware::Hardware` (Linux/Windows full
//! backends; other platforms return empty/unsupported fields).

use crate::cli::format::{format_bytes, print_json};
use crate::cli::help;
use crate::core::providers::sinf::SinfProvider;

pub(crate) fn hardware_command(args: &[String]) -> anyhow::Result<()> {
    if help::wants_help(&args[2..]) {
        help::show(help::HARDWARE);
        return Ok(());
    }
    let mut json = false;
    for arg in &args[2..] {
        match arg.as_str() {
            "--json" => json = true,
            other => help::usage_error(help::HARDWARE, &format!("unknown option '{other}'")),
        }
    }

    let provider = SinfProvider::try_new()
        .map_err(|error| anyhow::anyhow!("failed to initialize sinf: {error}"))?;
    let hardware = provider
        .hardware_inventory()
        .map_err(|error| anyhow::anyhow!("hardware inventory failed: {error}"))?;
    if json {
        let value = serde_json::to_value(&hardware)
            .map_err(|error| anyhow::anyhow!("failed to encode hardware JSON: {error}"))?;
        return print_json(&value);
    }
    print_hardware(&hardware);
    Ok(())
}

fn print_hardware(hardware: &sinf::hardware::Hardware) {
    if let Some(bios) = &hardware.bios {
        println!(
            "BIOS: {} {} ({})",
            option(&bios.vendor),
            option(&bios.version),
            option(&bios.release_date)
        );
    }
    if let Some(board) = &hardware.board {
        println!(
            "board: {} {} rev {}",
            option(&board.vendor),
            option(&board.name),
            option(&board.version)
        );
    }
    if let Some(chassis) = &hardware.chassis {
        println!(
            "chassis: {} {} serial {}",
            option(&chassis.vendor),
            option(&chassis.kind),
            option(&chassis.serial)
        );
    }

    if !hardware.memory_devices.is_empty() {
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

fn sensor_unit(kind: sinf::hardware::SensorKind) -> &'static str {
    match kind {
        sinf::hardware::SensorKind::Temperature => " C",
        sinf::hardware::SensorKind::Fan => " rpm",
        sinf::hardware::SensorKind::Voltage => " V",
        sinf::hardware::SensorKind::Current => " A",
        sinf::hardware::SensorKind::Power => " W",
        sinf::hardware::SensorKind::Other => "",
    }
}

fn option(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("-")
}

fn something_or<T: std::fmt::Display>(value: Option<T>, fallback: &str) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| fallback.to_string())
}
