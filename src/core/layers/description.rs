//! Fallback layer description derived from the manifest.

use xtop_layer_api::{LayerDescription, LayerManifest};

/// Build a description from the manifest when `describe` is unavailable.
pub(crate) fn from_manifest(manifest: &LayerManifest) -> LayerDescription {
    LayerDescription {
        name: manifest.name.clone(),
        version: manifest.version.clone(),
        kind: manifest.kind.clone(),
        description: manifest.description.clone(),
        usage: format!("xtop {}", manifest.name),
        commands: manifest.commands.clone(),
        actions: manifest.actions.clone(),
        config: manifest.config.clone(),
        state: manifest.state.clone(),
    }
}
