use std::process::Command;

use xtop_addon_api::model::BatteryInfo;

use super::parse::parse_pmset;

/// Battery state reported by `pmset`, mapped to the model contract used by
/// the battery widget (`"Charging"`/`"Discharging"` enable time readouts).
pub fn read_batteries() -> Vec<BatteryInfo> {
    let output = match Command::new("/usr/bin/pmset")
        .args(["-g", "batt"])
        .env("LC_ALL", "C")
        .output()
    {
        Ok(out) if out.status.success() => out.stdout,
        _ => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&output);
    parse_pmset(&text)
}
