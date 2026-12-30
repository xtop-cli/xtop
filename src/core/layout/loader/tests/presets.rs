use super::shipped::shipped;
use crate::core::layout::model::LayoutNode;

#[test]
fn test_preset_extras_parse_with_widget_options() {
    // The detail presets are external JSONC files under layouts/default;
    // they are loaded from disk here, not embedded in the module.
    let dashboard = shipped("Detail Dashboard");
    let network = shipped("Detail Network");
    let processes = shipped("Detail Processes");

    for def in [&dashboard, &network, &processes] {
        let (mut widgets, mut options) = (0usize, 0usize);
        collect_widgets(&def.root, &mut widgets, &mut options);
        assert!(widgets > 0, "{}: must reference widgets", def.name);
        assert!(options > 0, "{}: must showcase widget options", def.name);
    }

    // Spot-check the flagship option keys of the presets.
    assert_eq!(
        find_options(&dashboard.root, "processes"),
        Some(serde_json::json!({ "cpu": "total" }))
    );
    assert_eq!(
        find_options(&dashboard.root, "cpu"),
        Some(serde_json::json!({ "cores": "all", "show_freq": true }))
    );
    assert_eq!(
        find_options(&processes.root, "processes"),
        Some(serde_json::json!({ "cpu": "both" }))
    );
}

/// Count widget leaves and widget leaves carrying `options` in a tree.
fn collect_widgets(node: &LayoutNode, widgets: &mut usize, options: &mut usize) {
    match node {
        LayoutNode::Widget {
            name: _,
            options: opts,
        } => {
            *widgets += 1;
            if opts.is_some() {
                *options += 1;
            }
        }
        LayoutNode::Split { areas, .. } => {
            for area in areas {
                collect_widgets(&area.node, widgets, options);
            }
        }
    }
}

/// Options object of the first widget named `name` in pre-order, if any.
fn find_options(node: &LayoutNode, name: &str) -> Option<serde_json::Value> {
    match node {
        LayoutNode::Widget {
            name: widget_name,
            options,
        } => {
            if widget_name == name {
                options.clone()
            } else {
                None
            }
        }
        LayoutNode::Split { areas, .. } => {
            areas.iter().find_map(|area| find_options(&area.node, name))
        }
    }
}
