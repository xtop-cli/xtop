//! Dotted config path lookup and mutation.

use serde_json::{json, Value};

pub(super) fn get_path<'a>(mut value: &'a Value, path: &str) -> Option<&'a Value> {
    for part in path.split('.') {
        if part.is_empty() {
            return None;
        }
        value = match value {
            Value::Object(map) => map.get(part)?,
            Value::Array(items) => items.get(part.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(value)
}

pub(super) fn set_path(root: &mut Value, path: &str, value: Value) -> anyhow::Result<()> {
    let parts: Vec<&str> = path.split('.').collect();
    if parts.iter().any(|part| part.is_empty()) {
        anyhow::bail!("invalid config path '{path}'");
    }
    let Some((last, parents)) = parts.split_last() else {
        anyhow::bail!("invalid config path '{path}'");
    };
    let mut current = root;
    for part in parents {
        if !current.is_object() {
            anyhow::bail!("config path '{path}' crosses a non-object value");
        }
        current = current
            .as_object_mut()
            .expect("checked object")
            .entry((*part).to_string())
            .or_insert_with(|| json!({}));
    }
    if !current.is_object() {
        anyhow::bail!("config path '{path}' crosses a non-object value");
    }
    current
        .as_object_mut()
        .expect("checked object")
        .insert((*last).to_string(), value);
    Ok(())
}
