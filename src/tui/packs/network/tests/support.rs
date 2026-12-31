pub(super) use crate::core::pack::WidgetState;
pub(super) use crate::tui::packs::network::render;
pub(super) use crate::tui::packs::testkit::*;
pub(super) use ratatui::backend::TestBackend;
pub(super) use ratatui::layout::Rect;
pub(super) use ratatui::Terminal;
pub(super) use serde_json::json;
pub(super) use std::collections::VecDeque;

pub(super) fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`network` failed to render: {e}"));
}
