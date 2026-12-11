//! Plugin lifecycle wiring for [`AppState`]: manager installation, widget
//! refresh, enable/disable toggles and provider recollection.

use super::AppState;
use crate::core::addons::{self, metadata};
use crate::core::plugin_contract::SystemDataProvider;
use crate::core::plugins::{PluginInfo, PluginManager};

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

    /// Run one action on a plugin, widget or extension addon.
    ///
    /// Extension addons are executed directly (they are not registered as
    /// kernel plugins); plugin and widget addons go through the plugin
    /// manager so their lifecycle and capabilities stay enforced.
    pub fn run_addon_action(
        &mut self,
        kind: &str,
        id: &str,
        action: &str,
        params: &str,
    ) -> Result<String, String> {
        if kind == "extension" {
            return crate::core::addons::execute_extension(id, action, params)
                .unwrap_or_else(|| Err(format!("extension addon '{id}' is not installed")));
        }
        if kind != "plugin" && kind != "widget" {
            return Err(format!("{kind} addons do not expose actions"));
        }
        self.with_plugin_manager_mut(|manager, host| manager.execute(host, id, action, params))
            .ok_or_else(|| "plugin manager not initialized".to_string())?
            .map_err(|error| error.to_string())
    }

    /// Default params declared for an addon action.
    pub fn addon_action_params(&self, id: &str, action: &str) -> String {
        addons::find(id)
            .map(|addon| {
                metadata::actions(&addon)
                    .into_iter()
                    .find(|candidate| candidate.name == action)
                    .map(|candidate| candidate.params)
                    .unwrap_or_default()
            })
            .unwrap_or_default()
    }

    /// Run an addon action and show its result in the TUI notice line.
    pub fn run_addon_action_notice(&mut self, kind: &str, id: &str, action: &str, params: &str) {
        let message = match self.run_addon_action(kind, id, action, params) {
            Ok(output) => format!("{id} · {action}: {}", summarize(&output)),
            Err(error) => format!("{id} · {action}: {error}"),
        };
        self.notify(message);
    }

    /// Submit the custom addon action prompt (`action [params]`).
    pub fn submit_addon_input(&mut self) {
        let line = std::mem::take(&mut self.addon_input);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            self.notify("Type an action name first");
            return;
        }
        let (action, params) = trimmed
            .split_once(char::is_whitespace)
            .map(|(action, params)| (action, params.trim()))
            .unwrap_or((trimmed, ""));
        let Some((kind, id)) = self.addon_target.take() else {
            self.input_mode = crate::core::state::view::InputMode::Normal;
            return;
        };
        self.input_mode = crate::core::state::view::InputMode::Normal;
        self.run_addon_action_notice(&kind, &id, action, params);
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

fn summarize(output: &str) -> String {
    let single_line = output.split_whitespace().collect::<Vec<_>>().join(" ");
    if single_line.chars().count() <= 160 {
        single_line
    } else {
        let mut summary: String = single_line.chars().take(157).collect();
        summary.push_str("...");
        summary
    }
}
