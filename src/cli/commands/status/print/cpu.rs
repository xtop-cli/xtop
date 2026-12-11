//! CPU aggregate and per-core output.

use super::super::monitor::average_cpu;
use crate::core::plugin_contract::model::SystemSnapshot;

pub(super) fn print_cpu(snapshot: &SystemSnapshot) {
    let temp = if snapshot.cpu_temp > 0.0 {
        format!(", {:.1} C", snapshot.cpu_temp)
    } else {
        String::new()
    };
    println!("cpu: {:.1}%{}", average_cpu(snapshot), temp);
}

pub(super) fn print_cpu_cores(snapshot: &SystemSnapshot) {
    if snapshot.cpus.is_empty() {
        return;
    }
    println!("cores:");
    for cpu in &snapshot.cpus {
        let temp = cpu
            .temp_c
            .filter(|value| value.is_finite())
            .map(|value| format!(" {value:.1} C"))
            .unwrap_or_default();
        let governor = if cpu.governor.is_empty() {
            String::new()
        } else {
            format!(" {}", cpu.governor)
        };
        println!(
            "  {:<8} {:>6.1}%  {:>5} MHz{}{}",
            cpu.name, cpu.usage, cpu.frequency, temp, governor
        );
    }
}
