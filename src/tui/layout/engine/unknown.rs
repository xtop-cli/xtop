use super::render::resolve;
use crate::core::layout::{LayoutDef, LayoutNode};
use crate::core::plugins::runtime::PluginWidget;
use crate::core::state::AppState;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------------------
// Unknown-widget reporting (DR-3): a layout referencing a name no pack or
// plugin provides renders an empty area; that is a user-facing mistake, so
// the kernel warns once per widget name per process.
// ---------------------------------------------------------------------------

/// Widget names already reported as unknown this process.
pub(super) static REPORTED_UNKNOWN_WIDGETS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

/// Emit at most one stderr warning per unknown widget name per process.
fn warn_unknown_widget(layout: &str, name: &str) {
    if report_unknown_widget(name) {
        eprintln!("xtop: layout '{layout}' references unknown widget '{name}'");
    }
}

/// Mark a widget name as reported. Returns `true` on the first call for a
/// given name, `false` for every later call (the one-warning-per-name
/// guarantee). The set never shrinks, so the render path only pays for a
/// name once per process.
pub(super) fn report_unknown_widget(name: &str) -> bool {
    let reported = REPORTED_UNKNOWN_WIDGETS.get_or_init(|| Mutex::new(HashSet::new()));
    let Ok(mut seen) = reported.lock() else {
        return true;
    };
    seen.insert(name.to_string())
}

/// Walk the layout tree once per frame and warn about leaf names no pack or
/// plugin can render. Cheap (pure name collection over a small tree); the
/// per-name dedup keeps repeated frames silent.
pub(super) fn warn_unknown_widgets(
    state: &AppState,
    def: &LayoutDef,
    plugin_widgets: &HashMap<String, PluginWidget>,
) {
    fn walk<'a>(node: &'a LayoutNode, names: &mut Vec<&'a str>) {
        match node {
            LayoutNode::Widget { name, .. } => names.push(name),
            LayoutNode::Split { areas, .. } => {
                for area in areas {
                    walk(&area.node, names);
                }
            }
        }
    }

    let mut names = Vec::new();
    walk(&def.root, &mut names);
    for name in names {
        if !plugin_widgets.contains_key(name) && resolve(state, name).is_none() {
            warn_unknown_widget(&def.name, name);
        }
    }
}
