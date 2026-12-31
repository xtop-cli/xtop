use crate::core::plugins::runtime::{
    AlertThresholds, PluginCapability, PluginError, RuntimeConfig,
};

use super::state::PluginContext;

impl PluginContext<'_> {
    /// Kill a process by PID. Returns true if the signal was sent.
    /// Requires `KillProcesses` capability.
    pub fn kill_process(&mut self, pid: u32) -> Result<bool, PluginError> {
        self.check_capability(&PluginCapability::KillProcesses)?;
        Ok(self.host.kill_process(pid))
    }

    /// Set alert thresholds for CPU, memory, and disk.
    /// Requires `ModifyConfig` capability.
    pub fn set_alert_thresholds(
        &mut self,
        cpu: f64,
        mem: f64,
        disk: f64,
    ) -> Result<(), PluginError> {
        self.check_capability(&PluginCapability::ModifyConfig)?;
        self.host.set_alert_thresholds(cpu, mem, disk);
        Ok(())
    }

    /// Current alert thresholds.
    pub fn alerts(&self) -> AlertThresholds {
        self.host.alerts()
    }

    /// Current runtime configuration.
    pub fn config(&self) -> RuntimeConfig {
        self.host.config()
    }

    /// Switch to a theme by name. Returns true if found.
    /// Requires `ModifyConfig` capability.
    pub fn set_theme_by_name(&mut self, name: &str) -> Result<bool, PluginError> {
        self.check_capability(&PluginCapability::ModifyConfig)?;
        Ok(self.host.set_theme_by_name(name))
    }

    /// Switch to a layout by name. Returns true if found.
    /// Requires `ModifyConfig` capability.
    pub fn set_layout_by_name(&mut self, name: &str) -> Result<bool, PluginError> {
        self.check_capability(&PluginCapability::ModifyConfig)?;
        Ok(self.host.set_layout_by_name(name))
    }

    /// Set the update interval in milliseconds.
    /// Requires `ModifyConfig` capability.
    pub fn set_update_interval(&mut self, ms: u64) -> Result<(), PluginError> {
        self.check_capability(&PluginCapability::ModifyConfig)?;
        self.host.set_update_interval_ms(ms);
        Ok(())
    }
}
