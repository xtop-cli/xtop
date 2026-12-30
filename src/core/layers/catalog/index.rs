use serde::{Deserialize, Serialize};

use super::super::paths;

/// Per-repository index (`<layer-repo>/index.json`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct LayerIndex {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub catalog_version: String,
    #[serde(default)]
    pub entries: Vec<LayerIndexEntry>,
}

impl LayerIndex {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err(format!(
                "unsupported layer index schema_version {} (expected 1)",
                self.schema_version
            ));
        }
        let mut names = std::collections::BTreeSet::new();
        for entry in &self.entries {
            if !paths::valid_name(&entry.name) {
                return Err(format!("invalid layer entry name '{}'", entry.name));
            }
            if !names.insert(entry.name.clone()) {
                return Err(format!("duplicate layer entry '{}'", entry.name));
            }
            if !entry.kind.is_empty() && entry.kind != "layer" {
                return Err(format!(
                    "layer entry '{}' has kind '{}', expected 'layer'",
                    entry.name, entry.kind
                ));
            }
        }
        Ok(())
    }
}

/// One installable layer entry inside a repository index.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct LayerIndexEntry {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub runtime: String,
    /// Subdirectory inside the repo containing `xtop-layer.json` (`.` default).
    #[serde(default = "default_path")]
    pub path: String,
    /// Optional source override (local path or git URL) for this entry.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub sdk_version: String,
    #[serde(default)]
    pub min_xtop_version: String,
}

fn default_schema() -> u32 {
    1
}

fn default_kind() -> String {
    "layer".to_string()
}

fn default_path() -> String {
    ".".to_string()
}
