//! Discovery of installed layers plus the built-in `system` entry.

use std::fs;

use xtop_layer_api::LayerRuntime;

use super::builtin::builtin_system_manifest;
use super::manifest::{self, InstalledLayer};
use super::paths::{self, SYSTEM_LAYER};

/// Short description of one layer for listings.
#[derive(Clone, Debug)]
pub(crate) struct LayerSummary {
    pub name: String,
    pub version: String,
    pub description: String,
    pub runtime: LayerRuntime,
    pub builtin: bool,
}

/// Installed layers under `<config>/layers/`, sorted by name.
pub(crate) fn list() -> Vec<InstalledLayer> {
    let root = paths::layers_root();
    let entries = match fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            eprintln!("[xtop] failed to read {}: {error}", root.display());
            return Vec::new();
        }
    };
    let mut layers = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        match manifest::load(&dir) {
            Ok(layer) => layers.push(layer),
            Err(error) => eprintln!("[xtop] skipping layer {}: {error}", dir.display()),
        }
    }
    layers.sort_by(|a, b| a.manifest.name.cmp(&b.manifest.name));
    layers
}

/// Find one installed layer by name.
pub(crate) fn find(name: &str) -> Option<InstalledLayer> {
    list().into_iter().find(|layer| layer.manifest.name == name)
}

/// Built-in `system` first, then every installed layer.
pub(crate) fn summaries() -> Vec<LayerSummary> {
    let builtin = builtin_system_manifest();
    let mut out = vec![LayerSummary {
        name: SYSTEM_LAYER.to_string(),
        version: builtin.version,
        description: builtin.description,
        runtime: builtin.runtime,
        builtin: true,
    }];
    for layer in list() {
        out.push(LayerSummary {
            name: layer.manifest.name.clone(),
            version: layer.manifest.version.clone(),
            description: layer.manifest.description.clone(),
            runtime: layer.manifest.runtime,
            builtin: false,
        });
    }
    out
}
