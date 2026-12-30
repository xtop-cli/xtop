//! Layer installation paths and name validation.

use std::path::PathBuf;

use crate::core::config::config_dir;

/// Reserved name of the built-in native system layer.
pub(crate) const SYSTEM_LAYER: &str = "system";

/// Root directory of installed layers: `<config>/layers/`.
pub(crate) fn layers_root() -> PathBuf {
    config_dir().join("layers")
}

/// Directory of one installed layer: `<config>/layers/<name>/`.
pub(crate) fn layer_dir(name: &str) -> PathBuf {
    layers_root().join(name)
}

/// Persisted per-layer config file: `<config>/layers/<name>/config.json`.
pub(crate) fn config_path(name: &str) -> PathBuf {
    layer_dir(name).join("config.json")
}

/// Whether `name` is a single safe path segment usable as a layer id.
pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name != SYSTEM_LAYER
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}
