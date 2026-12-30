use std::path::Path;

use crate::core::plugins::runtime::{PluginCapability, PluginError};
use xtop_addon_api::model::{ProcessInfo, SystemInfo, SystemSnapshot};

use super::state::PluginContext;

impl PluginContext<'_> {
    /// Full system snapshot with all available metrics.
    ///
    /// Requires the `ReadSystemInfo` capability. Returns
    /// [`PluginError::Recoverable`] when the plugin did not declare it.
    pub fn snapshot(&self) -> Result<SystemSnapshot, PluginError> {
        self.check_capability(&PluginCapability::ReadSystemInfo)?;
        Ok(self.host.snapshot())
    }

    /// The top `n` processes by CPU usage, highest first.
    ///
    /// The contract sorts the snapshot's processes by `cpu_usage`
    /// descending before taking the first `n`, so the guarantee does not
    /// depend on the ordering produced by the data source.
    ///
    /// Requires the `ReadSystemInfo` capability. Returns
    /// [`PluginError::Recoverable`] when the plugin did not declare it.
    pub fn top_processes(&self, n: usize) -> Result<Vec<ProcessInfo>, PluginError> {
        let snap = self.snapshot()?;
        let mut processes = snap.processes;
        processes.sort_by(|a, b| b.cpu_usage.total_cmp(&a.cpu_usage));
        processes.truncate(n);
        Ok(processes)
    }

    /// Current system info (hostname, OS, kernel).
    ///
    /// Requires the `ReadSystemInfo` capability. Returns
    /// [`PluginError::Recoverable`] when the plugin did not declare it.
    pub fn system_info(&self) -> Result<SystemInfo, PluginError> {
        self.check_capability(&PluginCapability::ReadSystemInfo)?;
        Ok(self.host.system_info())
    }

    /// Plugin-specific data directory.
    ///
    /// The path is host-provided: the kernel decides where plugin data lives
    /// and passes it into [`PluginContext::new`]. The contract deliberately
    /// does not prescribe a concrete location, so it cannot drift from what
    /// the host actually hands out.
    pub fn data_dir(&self) -> &Path {
        &self.plugin_data_dir
    }
}
