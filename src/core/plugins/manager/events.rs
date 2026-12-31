use crate::core::plugins::runtime::{HostState, PluginError};

use super::state::PluginManager;

impl PluginManager {
    /// Call `on_tick` on every enabled plugin.
    /// Errors are caught per-plugin so one failing plugin does not affect others.
    pub fn tick_all(&mut self, state: &mut dyn HostState) {
        let base = self.plugin_data_base.clone();
        for slot in &mut self.plugins {
            if !slot.enabled {
                continue;
            }
            let id = slot.plugin.manifest().id.clone();
            let mut ctx = Self::build_context(&base, &*slot.plugin, state);
            if let Err(e) = slot.plugin.on_tick(&mut ctx) {
                eprintln!("[plugin:{id}] tick error: {e}");
            }
        }
    }

    /// Dispatch a key event to all plugins.
    /// Returns `true` if any plugin consumed the event.
    pub fn handle_key(&mut self, state: &mut dyn HostState, key: &str) -> bool {
        let base = self.plugin_data_base.clone();
        for slot in &mut self.plugins {
            if !slot.enabled {
                continue;
            }
            let id = slot.plugin.manifest().id.clone();
            let mut ctx = Self::build_context(&base, &*slot.plugin, state);
            match slot.plugin.on_key(&mut ctx, key) {
                Ok(true) => return true,
                Err(e) => eprintln!("[plugin:{id}] key error: {e}"),
                _ => {}
            }
        }
        false
    }

    /// Execute a command on the plugin identified by `plugin_id`.
    ///
    /// Returns the plugin's response string on success.
    pub fn execute(
        &mut self,
        state: &mut dyn HostState,
        plugin_id: &str,
        action: &str,
        params: &str,
    ) -> Result<String, PluginError> {
        let base = self.plugin_data_base.clone();
        for slot in &mut self.plugins {
            if !slot.enabled || slot.plugin.manifest().id != plugin_id {
                continue;
            }
            let mut ctx = Self::build_context(&base, &*slot.plugin, state);
            return slot.plugin.execute(&mut ctx, action, params);
        }
        Err(PluginError::Recoverable(format!(
            "plugin not found: {plugin_id}"
        )))
    }
}
