use super::tree::render_node;
use super::unknown::warn_unknown_widgets;
use crate::core::layout::LayoutDef;
use crate::core::pack::WidgetRenderer;
use crate::core::plugins::runtime::PluginWidget;
use crate::core::state::AppState;
use crate::tui::layout::pack_table::resolve_pack;
use ratatui::layout::Rect;
use ratatui::Frame;
use std::collections::HashMap;

/// Resolve the renderer for a widget name following the user's pack choice
/// (`style.pack` global or per-widget `style.widgets.<name>.pack`). Unknown
/// packs and names gracefully fall back to the base pack.
pub(super) fn resolve(state: &AppState, name: &str) -> Option<&'static WidgetRenderer> {
    resolve_pack(state.style.pack_for(name), name)
}

/// Render a layout definition within a given area.
///
/// `plugin_widgets` is an optional extension from plugins; plugin widgets
/// take precedence over every pack.
pub fn render_layout(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    def: &LayoutDef,
    plugin_widgets: &HashMap<String, PluginWidget>,
) {
    warn_unknown_widgets(state, def, plugin_widgets);
    render_node(f, state, area, &def.root, plugin_widgets);
}

/// Render a single named widget (used by fullscreen and minimal views).
/// Returns false when no renderer is registered for the name.
///
/// `options` are the layout node's display options of the widget instance
/// being rendered (DR-UX1). Pack renderers see them through
/// `WidgetState::widget_options` (widget-api) while they run; plugin widgets
/// render against `HostState` and keep receiving `None` this cycle.
pub fn render_named(
    f: &mut Frame,
    state: &mut AppState,
    name: &str,
    area: Rect,
    plugin_widgets: &HashMap<String, PluginWidget>,
    options: Option<&serde_json::Value>,
) -> bool {
    if let Some(widget) = plugin_widgets.get(name) {
        (widget.render)(f, state, area);
        return true;
    }
    if let Some(render_fn) = resolve(state, name) {
        // Set the active widget options for the duration of this render
        // call, then reset. Every pack render is preceded by a set, so even
        // a panicking renderer cannot leak stale options into a later frame
        // (the render loop does not recover panics).
        state.active_widget_options = options.cloned();
        render_fn(f, state, area);
        state.active_widget_options = None;
        return true;
    }
    false
}
