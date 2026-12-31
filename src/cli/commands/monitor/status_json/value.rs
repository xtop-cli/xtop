//! Top-level `xtop status` JSON object.

use crate::cli::format::finite_or_null;
use serde_json::{json, Value};
use xtop_addon_api::model::{SystemInfo, SystemSnapshot};

use super::cpu::cpu_value;
use super::devices::{batteries_value, gpus_value};
use super::memory::memory_value;
use super::network::{networks_value, routes_value};
use super::storage::{disk_io_value, disks_value};
use super::swap::swap_value;

pub(crate) fn status_value(snapshot: &SystemSnapshot, info: &SystemInfo) -> Value {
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
        "cpu": cpu_value(snapshot),
        "memory": memory_value(snapshot),
        "swap": swap_value(snapshot),
        "load": {
            "one": finite_or_null(snapshot.load_avg.one),
            "five": finite_or_null(snapshot.load_avg.five),
            "fifteen": finite_or_null(snapshot.load_avg.fifteen),
        },
        "uptime_seconds": snapshot.uptime,
        "disks": disks_value(snapshot),
        "disk_io": disk_io_value(snapshot),
        "networks": networks_value(snapshot),
        "routes": routes_value(snapshot),
        "dns_servers": snapshot.details.dns_servers,
        "batteries": batteries_value(snapshot),
        "gpus": gpus_value(snapshot),
    })
}
