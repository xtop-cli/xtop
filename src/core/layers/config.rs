//! Per-layer `config.json` load/save with schema defaults.

use std::fs;

use serde_json::{Map, Value};

use super::manifest::InstalledLayer;
use super::paths;

fn merge(defaults: Value, stored: Value) -> Value {
    match (defaults, stored) {
        (Value::Object(mut base), Value::Object(overrides)) => {
            for (key, value) in overrides {
                let merged = match base.remove(&key) {
                    Some(existing) => merge(existing, value),
                    None => value,
                };
                base.insert(key, merged);
            }
            Value::Object(base)
        }
        (_, stored) => stored,
    }
}

/// Effective layer config: stored `config.json` merged over schema defaults.
pub(crate) fn load_config(layer: &InstalledLayer) -> Value {
    let defaults = layer.manifest.config.defaults();
    let path = paths::config_path(&layer.manifest.name);
    let stored = fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or_else(|| Value::Object(Map::new()));
    merge(defaults, stored)
}

/// Save a layer config object to `<layer>/config.json`.
pub(crate) fn save_config(layer: &InstalledLayer, value: &Value) -> Result<(), String> {
    let path = paths::config_path(&layer.manifest.name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    fs::write(&path, text).map_err(|error| error.to_string())
}

/// Set a dot-separated key in the stored config and persist it.
pub(crate) fn set_config_value(
    layer: &InstalledLayer,
    key: &str,
    value: Value,
) -> Result<Value, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("config key must not be empty".to_string());
    }
    let mut config = load_config(layer);
    let root = config
        .as_object_mut()
        .ok_or_else(|| "layer config is not an object".to_string())?;
    let parts: Vec<&str> = key.split('.').filter(|part| !part.is_empty()).collect();
    if parts.is_empty() {
        return Err("config key must not be empty".to_string());
    }
    let mut current = root;
    for part in &parts[..parts.len() - 1] {
        let entry = current
            .entry((*part).to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        current = entry
            .as_object_mut()
            .ok_or_else(|| format!("config path '{key}' is not an object"))?;
    }
    current.insert(parts[parts.len() - 1].to_string(), value);
    save_config(layer, &config)?;
    Ok(config)
}

/// Remove the stored config so schema defaults apply again.
pub(crate) fn reset_config(layer: &InstalledLayer) -> Result<Value, String> {
    let path = paths::config_path(&layer.manifest.name);
    match fs::remove_file(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }
    Ok(load_config(layer))
}
