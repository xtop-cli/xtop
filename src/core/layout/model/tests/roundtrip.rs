use super::super::{Direction, LayoutArea, LayoutConstraint, LayoutDef, LayoutNode};

#[test]
fn test_layout_def_serde_roundtrip() {
    let def = LayoutDef {
        name: "RT".into(),
        root: LayoutNode::Split {
            direction: Direction::Vertical,
            areas: vec![LayoutArea {
                constraint: LayoutConstraint::Length(3),
                node: LayoutNode::Widget {
                    name: "header".into(),
                    options: None,
                },
            }],
        },
    };
    let json = serde_json::to_string(&def).unwrap();
    let back: LayoutDef = serde_json::from_str(&json).unwrap();
    assert_eq!(def, back);
}

#[test]
fn test_widget_without_options_serializes_unchanged() {
    // Backward compatibility (DR-UX2): no options -> byte-identical JSON
    // to the pre-DR-UX1 mirror serializer.
    let def = LayoutDef {
        name: "RT".into(),
        root: LayoutNode::Split {
            direction: Direction::Vertical,
            areas: vec![LayoutArea {
                constraint: LayoutConstraint::Length(3),
                node: LayoutNode::Widget {
                    name: "header".into(),
                    options: None,
                },
            }],
        },
    };
    let json = serde_json::to_string(&def).unwrap();
    assert_eq!(
        json,
        r#"{"name":"RT","root":{"direction":"vertical","areas":[{"size":3,"widget":"header"}]}}"#
    );
    let back: LayoutDef = serde_json::from_str(&json).unwrap();
    assert_eq!(def, back);
}
