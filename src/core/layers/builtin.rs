//! Built-in `system` layer backed by the native pack and JSONC layouts.

use xtop_layer_api::{LayerManifest, LayerRuntime};

use super::paths::SYSTEM_LAYER;

/// Whether `name` selects the built-in native system layer.
pub(crate) fn is_system(name: &str) -> bool {
    name.is_empty() || name == SYSTEM_LAYER
}

/// Manifest shown for the built-in `system` layer.
pub(crate) fn builtin_system_manifest() -> LayerManifest {
    LayerManifest {
        name: SYSTEM_LAYER.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        description: "Native system monitor (built-in pack and layouts)".to_string(),
        runtime: LayerRuntime::Native,
        entry: Some("(built-in)".to_string()),
        sdk_version: "0.0.1".to_string(),
        min_xtop_version: env!("CARGO_PKG_VERSION").to_string(),
        ..LayerManifest::default()
    }
}
