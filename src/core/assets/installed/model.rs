use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MANIFEST_SCHEMA: u32 = 1;

/// One installed asset entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledAsset {
    pub name: String,
    pub version: String,
    pub author: String,
    pub license: String,
    pub file: String,
    #[serde(default)]
    pub sha256: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InstalledManifest {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub themes: BTreeMap<String, InstalledAsset>,
    #[serde(default)]
    pub layouts: BTreeMap<String, InstalledAsset>,
}
