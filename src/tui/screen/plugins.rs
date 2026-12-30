use crate::core::plugins::runtime::PluginWidget;
use crate::core::state::AppState;
use crate::tui::layout::widget_node_options;
use std::collections::HashMap;

/// Build a plugin widget lookup map from AppState.
///
/// Plugin renderers only see [`HostState`](crate::core::plugins::runtime::HostState);
/// they keep precedence over every pack.
pub(crate) fn plugin_widgets(state: &AppState) -> HashMap<String, PluginWidget> {
    let mut map: HashMap<String, PluginWidget> = HashMap::new();
    for reg in &state.plugin_widgets {
        // `PluginWidget` is not `Clone` by contract; the render closure
        // (an `Arc`) is, so rebuild a lightweight copy per frame.
        map.insert(
            reg.name.clone(),
            PluginWidget {
                name: reg.name.clone(),
                render: reg.render.clone(),
            },
        );
    }
    map
}

/// Options of the first widget node named `name` in the current layout
/// (DR-UX1). Fullscreen/minimal widgets are rendered by name, so their
/// display options come from the layout they would render under; `None`
/// when the current layout has no such node (default behavior).
pub(super) fn current_widget_options(state: &AppState, name: &str) -> Option<serde_json::Value> {
    widget_node_options(&state.current_layout().root, name).cloned()
}
