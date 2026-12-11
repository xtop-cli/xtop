//! Derived monitoring metrics shared by more than one command.

use crate::core::plugin_contract::model::SystemSnapshot;

/// Arithmetic mean of the per-core CPU usage percentages.
pub(crate) fn average_cpu(snapshot: &SystemSnapshot) -> f64 {
    if snapshot.cpus.is_empty() {
        0.0
    } else {
        let total: f64 = snapshot.cpus.iter().map(|cpu| cpu.usage).sum();
        total / snapshot.cpus.len() as f64
    }
}
