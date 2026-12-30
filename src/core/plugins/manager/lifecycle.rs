use std::path::PathBuf;

use crate::core::plugins::runtime::{HostState, Plugin, PluginContext, PluginError};

use super::state::{PluginManager, PluginSlot};

impl PluginManager {
    /// Create a new manager with the base directory for plugin data.
    ///
    /// The base is the platform config dir (Linux `~/.config/xtop/plugins/`,
    /// macOS `~/Library/Application Support/xtop/plugins/`).
    pub fn new(plugin_data_base: PathBuf) -> Self {
        Self {
            plugins: Vec::new(),
            plugin_data_base,
        }
    }

    /// Register and enable a plugin.
    ///
    /// This calls `on_enable` on the plugin. If it fails, the plugin is not added
    /// and the error is logged.
    pub fn register(
        &mut self,
        mut plugin: Box<dyn Plugin>,
        state: &mut dyn HostState,
    ) -> Result<(), PluginError> {
        let id = plugin.manifest().id.clone();
        let data_dir = self.plugin_data_base.join(&id);
        std::fs::create_dir_all(&data_dir).map_err(|e| {
            PluginError::Recoverable(format!("failed to create plugin data dir for {id}: {e}"))
        })?;

        let capabilities = plugin.manifest().capabilities.clone();
        let mut ctx = PluginContext::new(state, data_dir, capabilities);

        plugin.on_enable(&mut ctx)?;

        self.plugins.push(PluginSlot {
            plugin,
            enabled: true,
        });
        Ok(())
    }

    /// Call `on_disable` on all plugins (e.g. on shutdown).
    pub fn disable_all(&mut self, state: &mut dyn HostState) {
        let base = self.plugin_data_base.clone();
        for slot in &mut self.plugins {
            if !slot.enabled {
                continue;
            }
            let id = slot.plugin.manifest().id.clone();
            let mut ctx = Self::build_context(&base, &*slot.plugin, state);
            if let Err(e) = slot.plugin.on_disable(&mut ctx) {
                eprintln!("[plugin:{id}] disable error: {e}");
            }
            slot.enabled = false;
        }
    }

    /// Enable or disable one plugin. Returns true when the state changed.
    pub fn set_enabled(
        &mut self,
        id: &str,
        enabled: bool,
        state: &mut dyn HostState,
    ) -> Result<bool, PluginError> {
        let base = self.plugin_data_base.clone();
        let Some(slot) = self
            .plugins
            .iter_mut()
            .find(|slot| slot.plugin.manifest().id == id)
        else {
            return Err(PluginError::Recoverable(format!("plugin not found: {id}")));
        };
        if slot.enabled == enabled {
            return Ok(false);
        }
        let mut ctx = Self::build_context(&base, &*slot.plugin, state);
        if enabled {
            slot.plugin.on_enable(&mut ctx)?;
        } else {
            slot.plugin.on_disable(&mut ctx)?;
        }
        slot.enabled = enabled;
        Ok(true)
    }
}
