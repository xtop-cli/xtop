pub(super) use crate::core::pack::WidgetState;
pub(super) use crate::tui::packs::summary::render;
pub(super) use crate::tui::packs::testkit::*;
pub(super) use ratatui::backend::TestBackend;
pub(super) use ratatui::layout::Rect;
pub(super) use ratatui::Terminal;

pub(super) fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`summary` failed to render: {e}"));
}
