use serde_json::json;

use crate::tui::packs::shared::options::{boolean, name_list, string};

#[test]
fn string_and_boolean_ignore_wrong_types() {
    let opts = json!({ "s": "x", "b": true, "n": 5 });
    assert_eq!(string(&opts, "s"), Some("x"));
    assert_eq!(string(&opts, "b"), None);
    assert_eq!(string(&opts, "missing"), None);
    assert_eq!(boolean(&opts, "b"), Some(true));
    assert_eq!(boolean(&opts, "n"), None);
    assert_eq!(boolean(&opts, "missing"), None);
}

#[test]
fn name_list_only_accepts_arrays_of_strings() {
    assert_eq!(
        name_list(&json!({ "l": ["a", "b"] }), "l"),
        Some(vec!["a".to_owned(), "b".to_owned()])
    );
    assert_eq!(
        name_list(&json!({ "l": ["a", 5] }), "l"),
        Some(vec!["a".to_owned()])
    );
    assert_eq!(name_list(&json!({ "l": "all" }), "l"), None);
    assert_eq!(name_list(&json!({}), "l"), None);
}
