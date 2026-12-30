use super::state::PluginManager;

/// Public metadata for the command bar and plugin management.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub enabled: bool,
}

impl PluginManager {
    /// Metadata for every registered plugin, enabled or not.
    pub fn plugin_infos(&self) -> Vec<PluginInfo> {
        self.plugins
            .iter()
            .map(|slot| {
                let manifest = slot.plugin.manifest();
                PluginInfo {
                    id: manifest.id,
                    name: manifest.name,
                    version: manifest.version,
                    description: manifest.description,
                    enabled: slot.enabled,
                }
            })
            .collect()
    }

    pub fn is_enabled(&self, id: &str) -> Option<bool> {
        self.plugins
            .iter()
            .find(|slot| slot.plugin.manifest().id == id)
            .map(|slot| slot.enabled)
    }
}
