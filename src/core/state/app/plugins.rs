//! Plugin lifecycle wiring for [`AppState`]: manager installation, widget
//! refresh, enable/disable toggles and provider recollection.

use super::AppState;
use crate::core::plugins::{PluginInfo, PluginManager};
use xtop_plugin_api::SystemDataProvider;

impl AppState {
    /// Set the plugin manager and inject extra data providers into the composite provider.
    /// Called once during initialization after all plugins are registered.
    pub fn init_plugins(
        &mut self,
        mgr: PluginManager,
        extra_providers: Vec<Box<dyn SystemDataProvider>>,
    ) {
        if !extra_providers.is_empty() {
            self.provider.add_extras(extra_providers);
        }
        self.plugin_manager = Some(mgr);
        self.refresh_plugin_widgets();
    }

    /// Collect plugin widgets into the state for the TUI renderer.
    pub fn refresh_plugin_widgets(&mut self) {
        if let Some(ref mgr) = self.plugin_manager {
            let registrations = mgr.collect_widgets();
            // Only accept if the plugin has RenderWidgets capability
            self.plugin_widgets = registrations;
        }
    }

    /// Metadata for every registered plugin, enabled or not.
    pub fn plugin_infos(&self) -> Vec<PluginInfo> {
        self.plugin_manager
            .as_ref()
            .map(PluginManager::plugin_infos)
            .unwrap_or_default()
    }

    /// Whether a registered plugin is currently enabled.
    pub fn is_plugin_enabled(&self, id: &str) -> bool {
        self.plugin_manager
            .as_ref()
            .and_then(|manager| manager.is_enabled(id))
            .unwrap_or(false)
    }

    /// Enable or disable one plugin and refresh providers/widgets.
    pub fn set_plugin_enabled(&mut self, id: &str, enabled: bool) -> anyhow::Result<bool> {
        let Some(result) =
            self.with_plugin_manager_mut(|manager, this| manager.set_enabled(id, enabled, this))
        else {
            anyhow::bail!("plugin manager is not initialized");
        };
        let changed = result.map_err(|error| anyhow::anyhow!("{error}"))?;
        if changed {
            if enabled {
                self.disabled_plugins.retain(|plugin| plugin != id);
            } else if !self.disabled_plugins.iter().any(|plugin| plugin == id) {
                self.disabled_plugins.push(id.to_string());
            }
            self.refresh_plugin_providers();
        }
        Ok(changed)
    }

    /// Recollect the enabled plugins' data providers and widget registrations.
    pub fn refresh_plugin_providers(&mut self) {
        let extras = self
            .plugin_manager
            .as_ref()
            .map(PluginManager::collect_data_providers)
            .unwrap_or_default();
        self.provider.add_extras(extras);
        self.refresh_plugin_widgets();
    }

    /// Safely access the plugin manager with a closure.
    /// Ensures the plugin manager is always restored after the operation.
    /// Returns `None` when no manager is initialized (pre-bootstrap or tests)
    /// instead of panicking; callers decide how to degrade.
    /// NOTE: does NOT call refresh_plugin_widgets — the caller must do it if needed.
    pub fn with_plugin_manager_mut<R>(
        &mut self,
        f: impl FnOnce(&mut PluginManager, &mut Self) -> R,
    ) -> Option<R> {
        let mut mgr = self.plugin_manager.take()?;
        let result = f(&mut mgr, self);
        self.plugin_manager = Some(mgr);
        Some(result)
    }
}
