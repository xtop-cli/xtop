use std::path::Path;

use crate::core::plugins::runtime::{HostState, Plugin, PluginCapability, PluginContext};

use super::state::PluginManager;

impl PluginManager {
    pub(super) fn plugin_has_capability(plugin: &dyn Plugin, cap: &PluginCapability) -> bool {
        plugin.manifest().capabilities.contains(cap)
    }

    pub(super) fn build_context<'a>(
        base: &Path,
        plugin: &dyn Plugin,
        state: &'a mut dyn HostState,
    ) -> PluginContext<'a> {
        let id = plugin.manifest().id.clone();
        let capabilities = plugin.manifest().capabilities.clone();
        PluginContext::new(state, base.join(&id), capabilities)
    }
}
