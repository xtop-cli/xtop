//! Controlled `Draw` escape node: replay versioned widget-wire ops clipped to
//! the node rect through the shared replay implementation.

use ratatui::layout::Rect;
use ratatui::Frame;
use xtop_addon_api::widget::DrawList;
use xtop_layer_api::scene::DrawNode;

pub(super) fn render(f: &mut Frame, area: Rect, node: &DrawNode) {
    let list = DrawList {
        ops: node.ops.clone(),
    };
    crate::core::addons::wasm::replay::replay(f, area, &list);
}
