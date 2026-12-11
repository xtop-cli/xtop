//! Assemble the full guest state from a plugin context.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::addons::contract::widget as c;
use crate::core::plugin_contract::{PluginContext, PluginError};

use super::snapshot::snapshot_to_contract;

/// Assemble the full guest state for one tick.
///
/// `width`/`height` are the last known widget-area size (zero before the
/// first frame; the host updates them at render time).
pub fn state_from_context(
    ctx: &PluginContext,
    tick: u64,
    width: u16,
    height: u16,
    max_processes: usize,
) -> Result<c::State, PluginError> {
    let snapshot = ctx.snapshot()?;
    let config = ctx.config();
    let alerts = ctx.alerts();
    let unix_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    Ok(c::State {
        tick,
        unix_time,
        width,
        height,
        config: c::RuntimeConfig {
            theme: config.theme,
            layout: config.layout,
            interval_ms: config.interval_ms,
            hostname: config.hostname,
        },
        alerts: c::Alerts {
            cpu_high: alerts.cpu_high,
            mem_high: alerts.mem_high,
            disk_high: alerts.disk_high,
        },
        snapshot: snapshot_to_contract(&snapshot, max_processes),
    })
}
