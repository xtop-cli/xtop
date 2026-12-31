use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::core::plugins::runtime::{Plugin, PluginContext, PluginError, PluginManifest};

use super::AddonPlugin;

impl Plugin for AddonPlugin {
    fn manifest(&self) -> PluginManifest {
        self.plugin_manifest.clone()
    }

    fn on_tick(&mut self, _ctx: &mut PluginContext) -> Result<(), PluginError> {
        self.tick = self.tick.wrapping_add(1);
        let unix_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0);
        let params = json!({"unix_time": unix_time, "tick": self.tick});
        if let Err(error) = self.call("tick", params) {
            eprintln!("[addon:{}] tick error: {error}", self.manifest.id);
        }
        Ok(())
    }

    fn execute(
        &mut self,
        _ctx: &mut PluginContext,
        action: &str,
        params: &str,
    ) -> Result<String, PluginError> {
        let value = self.call("execute", json!({"action": action, "params": params}))?;
        Ok(match value {
            Value::String(text) => text,
            other => other.to_string(),
        })
    }

    fn on_disable(&mut self, _ctx: &mut PluginContext) -> Result<(), PluginError> {
        self.host.shutdown();
        Ok(())
    }
}
