use std::fmt;

use serde_json::Value;

use crate::core::addons::manifest::InstalledAddon;
use crate::core::plugins::runtime::{PluginError, PluginManifest};
use xtop_addon_api::AddonManifest;

use super::capability::map_capability;
use super::transport::PluginHost;

/// A runtime addon driven through the kernel plugin lifecycle.
pub(crate) struct AddonPlugin {
    pub(super) manifest: AddonManifest,
    pub(super) plugin_manifest: PluginManifest,
    pub(super) host: PluginHost,
    pub(super) tick: u64,
}

impl AddonPlugin {
    /// Build a plugin bridge for one installed process or wasm plugin addon.
    pub(crate) fn new(installed: InstalledAddon) -> Result<Self, String> {
        let entrypoint = installed
            .entrypoint
            .ok_or_else(|| format!("addon '{}' has no entrypoint", installed.manifest.id))?;
        let host = PluginHost::for_protocol(installed.manifest.protocol, entrypoint)?;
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
            host,
            tick: 0,
        })
    }

    pub(super) fn call(&mut self, method: &str, params: Value) -> Result<Value, PluginError> {
        self.host
            .request(method, params)
            .map_err(PluginError::Recoverable)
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
