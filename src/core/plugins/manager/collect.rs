use crate::core::plugins::runtime::{PluginCapability, PluginWidget, SystemDataProvider};

use super::state::PluginManager;

impl PluginManager {
    /// Collect all data providers from plugins for use in CompositeProvider.
    /// Only includes providers from plugins with `ReadSystemInfo` capability.
    pub fn collect_data_providers(&self) -> Vec<Box<dyn SystemDataProvider>> {
        let mut providers: Vec<Box<dyn SystemDataProvider>> = Vec::new();
        for slot in &self.plugins {
            if !slot.enabled {
                continue;
            }
            if Self::plugin_has_capability(&*slot.plugin, &PluginCapability::ReadSystemInfo) {
                if let Some(provider) = slot.plugin.data_provider() {
                    providers.push(provider);
                }
            }
        }
        providers
    }

    /// Collect all widget registrations from plugins.
    /// Only includes widgets from plugins with `RenderWidgets` capability.
    pub fn collect_widgets(&self) -> Vec<PluginWidget> {
        let mut widgets: Vec<PluginWidget> = Vec::new();
        for slot in &self.plugins {
            if !slot.enabled {
                continue;
            }
            if Self::plugin_has_capability(&*slot.plugin, &PluginCapability::RenderWidgets) {
                if let Some(widget) = slot.plugin.widget() {
                    widgets.push(widget);
                }
            }
        }
        widgets
    }
}
