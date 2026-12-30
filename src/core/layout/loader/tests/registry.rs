use super::shipped::shipped;
use crate::core::layout::model::LayoutNode;

#[test]
fn test_detail_presets_reference_registry_widget_names() {
    // UX8.5: the detail presets may only reference widget names the
    // registry will provide — the base pack ids plus the UX8.4 arrivals
    // `summary` and `sensors`. The loader never validates names (they are
    // resolved at render time), so this pins the preset files instead.
    const REGISTRY_NAMES: &[&str] = &[
        "header",
        "cpu",
        "memory",
        "storage",
        "network",
        "processes",
        "disk_io",
        "battery",
        "gpu",
        "summary",
        "sensors",
    ];
    let presets = [
        shipped("Detail Dashboard"),
        shipped("Detail Network"),
        shipped("Detail Processes"),
    ];
    for def in &presets {
        let names = collect_names(&def.root);
        assert!(!names.is_empty(), "{}: must reference widgets", def.name);
        for name in &names {
            assert!(
                REGISTRY_NAMES.contains(&name.as_str()),
                "{}: unknown widget '{name}'",
                def.name
            );
        }
    }
    // The full-monitor preset includes both new dense widgets.
    let dashboard = collect_names(&presets[0].root);
    for required in ["header", "cpu", "summary", "sensors", "processes"] {
        assert!(
            dashboard.iter().any(|n| n == required),
            "Detail Dashboard must reference '{required}'"
        );
    }
    let network = collect_names(&presets[1].root);
    for required in ["network", "disk_io", "summary", "processes"] {
        assert!(
            network.iter().any(|n| n == required),
            "Detail Network must reference '{required}'"
        );
    }
    let processes = collect_names(&presets[2].root);
    for required in ["summary", "cpu", "processes"] {
        assert!(
            processes.iter().any(|n| n == required),
            "Detail Processes must reference '{required}'"
        );
    }
}

/// Unique widget names referenced by a tree, in pre-order of first
/// occurrence.
fn collect_names(node: &LayoutNode) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    fn walk(node: &LayoutNode, out: &mut Vec<String>) {
        match node {
            LayoutNode::Widget { name, .. } => {
                if !out.iter().any(|n| n == name) {
                    out.push(name.clone());
                }
            }
            LayoutNode::Split { areas, .. } => {
                for area in areas {
                    walk(&area.node, out);
                }
            }
        }
    }
    walk(node, &mut out);
    out
}
