use serde::{Deserialize, Serialize};

use super::Snapshot;

/// Everything a runtime widget may read on a tick.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    /// Monotonic tick counter since the widget was loaded.
    pub tick: u64,
    /// Unix time in seconds, supplied by the host.
    pub unix_time: u64,
    /// Width of the widget area as of the last render call.
    pub width: u16,
    /// Height of the widget area as of the last render call.
    pub height: u16,
    /// Kernel runtime configuration.
    pub config: RuntimeConfig,
    /// Current alert thresholds.
    pub alerts: Alerts,
    /// System sample for this tick.
    pub snapshot: Snapshot,
}

/// Host runtime configuration visible to widgets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    pub theme: String,
    pub layout: String,
    pub interval_ms: u64,
    pub hostname: String,
}

/// Alert thresholds as percentages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alerts {
    pub cpu_high: f64,
    pub mem_high: f64,
    pub disk_high: f64,
}
