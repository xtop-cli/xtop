//! JSON projection for one selected status section.

use serde_json::Value;

use super::model::StatusSection;

/// Keep the schema/kind envelope and only the requested section's JSON key.
pub(crate) fn status_section_value(value: &Value, section: StatusSection) -> Value {
    let Some(key) = section.json_key() else {
        return value.clone();
    };
    let mut object = serde_json::Map::new();
    for key in ["schema", "kind"] {
        if let Some(value) = value.get(key) {
            object.insert(key.to_string(), value.clone());
        }
    }
    if let Some(value) = value.get(key) {
        object.insert(key.to_string(), value.clone());
    }
    Value::Object(object)
}
