use serde::{Deserialize, Serialize};

use super::{AddonKind, AddonProtocol, ADDON_SCHEMA, SCHEMA};

fn default_schema() -> u32 {
    SCHEMA
}

/// An addon manifest stored as `<config>/<kind.dir_name()>/<id>/manifest.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddonManifest {
    /// Manifest schema version; must equal [`ADDON_SCHEMA`].
    #[serde(default = "default_schema")]
    pub schema: u32,
    /// Stable addon id; also names the addon directory.
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Addon version string.
    pub version: String,
    /// Kind of addon (selects the host integration).
    pub kind: AddonKind,
    /// Runtime protocol used between host and addon.
    pub protocol: AddonProtocol,
    /// Entrypoint relative to the addon directory; required for executable addons.
    #[serde(default)]
    pub entrypoint: Option<String>,
    /// Optional human-readable description.
    #[serde(default)]
    pub description: Option<String>,
    /// Capabilities the addon requests from the host.
    #[serde(default)]
    pub capabilities: Vec<String>,
}

impl AddonManifest {
    /// Validate the schema, required fields and protocol entrypoint rules.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != ADDON_SCHEMA {
            return Err(format!(
                "unsupported addon schema {} (expected {})",
                self.schema, ADDON_SCHEMA
            ));
        }
        if self.id.trim().is_empty() {
            return Err("addon id must not be empty".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("addon name must not be empty".to_string());
        }
        if self.version.trim().is_empty() {
            return Err("addon version must not be empty".to_string());
        }
        let has_entrypoint = self
            .entrypoint
            .as_deref()
            .is_some_and(|entry| !entry.trim().is_empty());
        match self.protocol {
            AddonProtocol::ProcessJsonV1 | AddonProtocol::WasmV1 if !has_entrypoint => {
                return Err(
                    "entrypoint is required for process_json_v1 and wasm_v1 addons".to_string(),
                );
            }
            AddonProtocol::DataV1 if self.entrypoint.is_some() => {
                return Err("entrypoint is not allowed for data_v1 addons".to_string());
            }
            _ => {}
        }
        Ok(())
    }
}
