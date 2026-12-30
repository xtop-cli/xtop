use serde_json::json;

use crate::tui::packs::shared::options::{core_selection, parse_core_spec, CoreSelection};

#[test]
fn core_spec_parses_ranges_and_dedups() {
    assert_eq!(parse_core_spec("0,2,4-7"), Some(vec![0, 2, 4, 5, 6, 7]));
    assert_eq!(parse_core_spec("7-7"), Some(vec![7]));
    assert_eq!(parse_core_spec("4,4,4"), Some(vec![4]));
    assert_eq!(parse_core_spec("7-4"), None);
    assert_eq!(parse_core_spec("0,x"), None);
    assert_eq!(parse_core_spec("0,"), None);
    assert_eq!(parse_core_spec(""), None);
    assert_eq!(parse_core_spec("all"), None);
}

#[test]
fn core_selection_maps_all_and_specs() {
    assert_eq!(core_selection(&json!({}), "cores"), CoreSelection::All);
    assert_eq!(
        core_selection(&json!({ "cores": "all" }), "cores"),
        CoreSelection::All
    );
    assert_eq!(
        core_selection(&json!({ "cores": "0,2-3" }), "cores"),
        CoreSelection::Ids(vec![0, 2, 3])
    );
    // Malformed spec falls back to "all" (never break rendering).
    assert_eq!(
        core_selection(&json!({ "cores": "nope" }), "cores"),
        CoreSelection::All
    );
}
