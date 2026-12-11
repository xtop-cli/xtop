//! Host identity, CPU model, load and uptime output.

use crate::cli::format::format_uptime;
use crate::core::plugin_contract::model::{SystemInfo, SystemSnapshot};

pub(super) fn print_host(info: &SystemInfo) {
    println!("host: {}", empty_dash(&info.hostname));
    println!(
        "os: {} ({})",
        empty_dash(&info.os_version),
        empty_dash(&info.kernel)
    );
}

pub(super) fn print_host_section(info: &SystemInfo) {
    print_host(info);
    print_cpu_model(info);
    if !info.desktop_env.is_empty() {
        println!("desktop: {}", info.desktop_env);
    }
    if !info.shell.is_empty() {
        println!("shell: {}", info.shell);
    }
    if let Some(power) = info.package_power_w.filter(|value| value.is_finite()) {
        println!("package power: {power:.1} W");
    }
}

pub(super) fn print_cpu_model(info: &SystemInfo) {
    if let Some(model) = info.cpu_model.as_deref() {
        println!("cpu model: {model}");
    }
}

pub(super) fn print_load(snapshot: &SystemSnapshot) {
    println!(
        "load: {:.2} {:.2} {:.2}",
        snapshot.load_avg.one, snapshot.load_avg.five, snapshot.load_avg.fifteen
    );
}

pub(super) fn print_uptime(snapshot: &SystemSnapshot) {
    println!("uptime: {}", format_uptime(snapshot.uptime));
}

fn empty_dash(value: &str) -> &str {
    if value.is_empty() {
        "-"
    } else {
        value
    }
}
