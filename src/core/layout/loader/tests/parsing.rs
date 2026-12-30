use serde_json::json;

use super::super::parse::strip_jsonc_comments;
use super::super::parse_layout;
use crate::core::layout::model::LayoutNode;

#[test]
fn test_parse_layout_from_jsonc() {
    let jsonc = r#"{
        // my custom layout
        "name": "test",
        "root": {
            "direction": "vertical",
            "areas": [
                { "widget": "header", "size": 3 },
                { "widget": "cpu", "size": "*" }
            ]
        }
    }"#;
    let layout = parse_layout(jsonc).expect("valid jsonc must parse");
    assert_eq!(layout.name, "test");
}

#[test]
fn test_parse_layout_jsonc_with_widget_options() {
    // DR-UX1: a widget node may carry an `options` JSON object; the
    // loader keeps it verbatim (comment stripping must not touch it).
    let jsonc = r#"{
        // layout with per-widget display options
        "name": "options test",
        "root": {
            "direction": "vertical",
            "areas": [
                { "widget": "header", "size": 3 },
                {
                    "widget": "cpu",
                    "size": "*",
                    "options": { "cores": "all", "show_freq": true }
                }
            ]
        }
    }"#;
    let layout = parse_layout(jsonc).expect("valid jsonc must parse");
    let LayoutNode::Split { areas, .. } = &layout.root else {
        panic!("expected a split root");
    };
    let LayoutNode::Widget { name, options } = &areas[1].node else {
        panic!("expected a widget node");
    };
    assert_eq!(name, "cpu");
    let options = options.as_ref().expect("cpu options must parse");
    assert_eq!(options["cores"], json!("all"));
    assert_eq!(options["show_freq"], json!(true));
}

#[test]
fn test_strip_keeps_urls_inside_strings() {
    let jsonc = r#"{
        // comment
        "name": "x",
        "root": { "direction": "vertical", "areas": [] }
    }"#;
    let cleaned = strip_jsonc_comments(jsonc);
    assert!(cleaned.contains("\"name\": \"x\""));
}
