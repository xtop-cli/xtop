use serde_json::json;

use super::super::parse::LayoutAreaRaw;
use super::super::{Direction, LayoutArea, LayoutConstraint, LayoutDef, LayoutNode};

#[test]
fn test_widget_options_roundtrip_preserves_content() {
    // Options are an opaque passthrough: nested objects, arrays and
    // unknown keys must survive the round trip untouched.
    let options = json!({
        "cpu": "total",
        "cores": { "filter": [0, 2, "4-7"], "note": null },
        "show_freq": true,
    });
    let def = LayoutDef {
        name: "RT".into(),
        root: LayoutNode::Split {
            direction: Direction::Vertical,
            areas: vec![
                LayoutArea {
                    constraint: LayoutConstraint::Length(3),
                    node: LayoutNode::Widget {
                        name: "header".into(),
                        options: None,
                    },
                },
                LayoutArea {
                    constraint: LayoutConstraint::Fill,
                    node: LayoutNode::Widget {
                        name: "cpu".into(),
                        options: Some(options.clone()),
                    },
                },
            ],
        },
    };
    let json = serde_json::to_string(&def).unwrap();
    assert!(json.contains("\"options\":"));
    let back: LayoutDef = serde_json::from_str(&json).unwrap();
    assert_eq!(def, back);
    // Spot-check the passthrough content on the parsed side.
    let LayoutNode::Split { areas, .. } = &back.root else {
        panic!("expected split root");
    };
    let LayoutNode::Widget {
        name,
        options: parsed_options,
    } = &areas[1].node
    else {
        panic!("expected widget node");
    };
    assert_eq!(name, "cpu");
    assert_eq!(parsed_options.as_ref().unwrap(), &options);
}

#[test]
fn test_widget_options_absent_and_null_parse_to_none() {
    let absent = parse_root_area(r#"{"widget":"cpu"}"#);
    assert!(matches!(absent, LayoutNode::Widget { options: None, .. }));
    let null = parse_root_area(r#"{"widget":"cpu","options":null}"#);
    assert!(matches!(null, LayoutNode::Widget { options: None, .. }));
}

/// Parse a bare root area object (the grammar every area shares).
fn parse_root_area(src: &str) -> LayoutNode {
    let raw: LayoutAreaRaw = serde_json::from_str(src).unwrap();
    LayoutArea::try_from(raw).unwrap().node
}
