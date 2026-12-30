//! Embedded widget scene node: resolve native packs, plugin and addon widgets.

use ratatui::layout::Rect;
use ratatui::Frame;
use xtop_layer_api::scene::WidgetNode;

use crate::core::state::AppState;
use crate::tui::layout::render_named;
use crate::tui::screen::plugins::plugin_widgets;

pub(super) fn render(f: &mut Frame, area: Rect, node: &WidgetNode, app: &mut AppState) {
    let widgets = plugin_widgets(app);
    let _ = render_named(f, app, &node.name, area, &widgets, node.options.as_ref());
}
