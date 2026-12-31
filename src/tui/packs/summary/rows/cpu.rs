//! Machine-average CPU usage.

use xtop_addon_api::model::SystemSnapshot;

/// The machine-average CPU usage over the snapshot's cores (0 with none).
pub(crate) fn cpu_avg(snap: &SystemSnapshot) -> f64 {
    if snap.cpus.is_empty() {
        0.0
    } else {
        snap.cpus.iter().map(|c| c.usage).sum::<f64>() / snap.cpus.len() as f64
    }
}
