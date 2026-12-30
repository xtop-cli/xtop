//! Typed option value helpers.

use serde_json::Value;

/// The value of a string-valued option key.
///
/// `None` when the key is absent, not a string, or the object itself is
/// missing. Renderers fall back to their documented default.
pub fn string<'a>(options: &'a Value, key: &str) -> Option<&'a str> {
    options.get(key).and_then(Value::as_str)
}

/// The value of a bool-valued option key.
///
/// Returns `None` when the key is absent or not a boolean.
pub fn boolean(options: &Value, key: &str) -> Option<bool> {
    options.get(key).and_then(Value::as_bool)
}

/// A list of names (e.g. interface or mount names) under `key`.
///
/// `None` when the key is absent or not an array of strings. Malformed
/// entries are skipped; an array with no usable entry yields `Some(vec![])`
/// (the caller decides the fallback, usually "all").
pub fn name_list(options: &Value, key: &str) -> Option<Vec<String>> {
    let entries = options.get(key)?.as_array()?;
    let names: Vec<String> = entries
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    Some(names)
}

/// A string list under `key` (an array of names) or the special value
/// `"all"`.
///
/// Returns `Some(None)` for `"all"`/absent and `Some(Some(names))` for a
/// usable array; `None` only when the value is a string that is not `"all"`
/// or a non-array non-string value.
pub fn all_or_names(options: &Value, key: &str) -> Option<Option<Vec<String>>> {
    match options.get(key) {
        None => Some(None),
        Some(value) if value.as_str() == Some("all") => Some(None),
        Some(value) if value.is_array() => name_list(options, key).map(Some),
        Some(_) => None,
    }
}
