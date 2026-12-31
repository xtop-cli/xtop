use std::path::PathBuf;

use crate::core::plugins::runtime::{HostState, PluginCapability, PluginError};

/// Context passed to plugin lifecycle methods.
///
/// Provides safe, limited access to application state and plugin-specific
/// directories. The live kernel state is only reachable through the
/// [`HostState`] view enforced by capability checks.
pub struct PluginContext<'a> {
    pub(super) host: &'a mut dyn HostState,
    pub(super) plugin_data_dir: PathBuf,
    pub(super) capabilities: Vec<PluginCapability>,
}

impl<'a> PluginContext<'a> {
    /// Create a new context. Used by the kernel host.
    pub fn new(
        host: &'a mut dyn HostState,
        plugin_data_dir: PathBuf,
        capabilities: Vec<PluginCapability>,
    ) -> Self {
        Self {
            host,
            plugin_data_dir,
            capabilities,
        }
    }

    pub(super) fn check_capability(&self, cap: &PluginCapability) -> Result<(), PluginError> {
        if self.capabilities.contains(cap) {
            Ok(())
        } else {
            Err(PluginError::Recoverable(format!(
                "plugin does not have required capability: {:?}",
                cap
            )))
        }
    }
}
