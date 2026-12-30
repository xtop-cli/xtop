pub(super) use crate::core::pack::WidgetState;
pub(super) use crate::tui::packs::processes::options::{format_total_cpu, window_start};
pub(super) use crate::tui::packs::testkit::*;
pub(super) use ratatui::backend::TestBackend;
pub(super) use ratatui::layout::Rect;
pub(super) use ratatui::style::Modifier;
pub(super) use ratatui::Terminal;
pub(super) use serde_json::json;
pub(super) use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::render;

pub(super) fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`processes` failed to render: {e}"));
}
