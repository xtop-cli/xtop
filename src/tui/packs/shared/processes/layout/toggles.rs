//! Optional column toggles from the `columns` option object.

use serde_json::Value;

/// Resolve the `columns` option object (all three default `true`).
pub fn column_toggles(opts: Option<&Value>) -> (bool, bool, bool) {
    let Some(obj) = opts
        .and_then(|o| o.get("columns"))
        .and_then(Value::as_object)
    else {
        return (true, true, true);
    };
    let memory = obj.get("memory").and_then(Value::as_bool).unwrap_or(true);
    let user = obj.get("user").and_then(Value::as_bool).unwrap_or(true);
    let cmd = obj.get("cmd").and_then(Value::as_bool).unwrap_or(true);
    (memory, user, cmd)
}
