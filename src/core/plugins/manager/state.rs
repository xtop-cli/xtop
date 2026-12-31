use std::fmt::Debug;
use std::path::PathBuf;

use crate::core::plugins::runtime::Plugin;

pub(super) struct PluginSlot {
    pub(super) plugin: Box<dyn Plugin>,
    pub(super) enabled: bool,
}

/// Manages the lifecycle of all loaded plugins.
///
/// Responsibilities:
/// - Loading and enabling plugins at startup
/// - Dispatching tick, key, and command events
/// - Collecting data providers and widgets from plugins
/// - Error isolation (a failing plugin does not crash xtop)
/// - Plugin persistence directory management
pub struct PluginManager {
    pub(super) plugins: Vec<PluginSlot>,
    pub(super) plugin_data_base: PathBuf,
}

impl Debug for PluginManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PluginManager")
            .field("count", &self.plugins.len())
            .finish()
    }
}
