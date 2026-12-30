use super::super::AppState;
use crate::core::addons::{self, metadata};

impl AppState {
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
