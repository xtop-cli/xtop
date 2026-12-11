//! `Plugin` bridge for installed `process_json_v1` addons.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use super::contract::{AddonManifest, AddonProtocol};
use crate::core::plugin_contract::{
    Plugin, PluginCapability, PluginContext, PluginError, PluginManifest,
};
use serde_json::{json, Value};

use crate::core::addons::host::ProcessHost;
use crate::core::addons::manifest::InstalledAddon;

/// A runtime addon driven through the kernel plugin lifecycle.
pub(crate) struct AddonPlugin {
    manifest: AddonManifest,
    plugin_manifest: PluginManifest,
    host: ProcessHost,
    tick: u64,
}

impl AddonPlugin {
    /// Build a plugin bridge for one installed process addon.
    pub(crate) fn new(installed: InstalledAddon) -> Result<Self, String> {
        if installed.manifest.protocol != AddonProtocol::ProcessJsonV1 {
            return Err(format!(
                "addon '{}' in {} uses {}; plugin addons need process_json_v1",
                installed.manifest.id,
                installed.dir.display(),
                installed.manifest.protocol.as_str()
            ));
        }
        let entrypoint = installed
            .entrypoint
            .ok_or_else(|| format!("addon '{}' has no entrypoint", installed.manifest.id))?;
        let plugin_manifest = PluginManifest {
            id: installed.manifest.id.clone(),
            name: installed.manifest.name.clone(),
            version: installed.manifest.version.clone(),
            description: installed.manifest.description.clone().unwrap_or_default(),
            capabilities: installed
                .manifest
                .capabilities
                .iter()
                .map(|capability| map_capability(capability))
                .collect(),
        };
        Ok(Self {
            manifest: installed.manifest,
            plugin_manifest,
            host: ProcessHost::new(entrypoint),
            tick: 0,
        })
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, PluginError> {
        self.host
            .request(method, params)
            .map_err(PluginError::Recoverable)
    }
}

fn map_capability(value: &str) -> PluginCapability {
    match value {
        "ReadSystemInfo" => PluginCapability::ReadSystemInfo,
        "KillProcesses" => PluginCapability::KillProcesses,
        "ModifyConfig" => PluginCapability::ModifyConfig,
        "RenderWidgets" => PluginCapability::RenderWidgets,
        other => PluginCapability::Custom(other.to_string()),
    }
}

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

impl fmt::Debug for AddonPlugin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AddonPlugin")
            .field("id", &self.manifest.id)
            .field("host", &self.host)
            .finish()
    }
}
