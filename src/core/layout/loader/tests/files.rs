use std::path::Path;

use super::super::{default_layouts, load_layouts_from_dir, merge_layouts};

#[test]
fn test_merge_user_overrides_default() {
    let mut defaults = default_layouts();
    defaults.truncate(1); // keep only Dashboard
    let mut custom = defaults.clone();
    custom[0].root = crate::core::layout::model::LayoutNode::Split {
        direction: crate::core::layout::model::Direction::Horizontal,
        areas: vec![],
    };
    custom.push(crate::core::layout::model::LayoutDef {
        name: "My Layout".into(),
        root: crate::core::layout::model::LayoutNode::Split {
            direction: crate::core::layout::model::Direction::Vertical,
            areas: vec![],
        },
    });
    let merged = merge_layouts(defaults, custom.clone());
    assert_eq!(merged.len(), 2);
    assert_eq!(merged[0].root, custom[0].root);
    assert_eq!(merged[1].name, "My Layout");
}

#[test]
fn test_load_from_missing_dir_is_empty() {
    let dir = Path::new("/nonexistent/xtop-dev-layout-test");
    assert!(load_layouts_from_dir(dir).is_empty());
}
