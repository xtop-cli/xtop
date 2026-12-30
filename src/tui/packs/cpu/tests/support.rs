pub(super) use crate::core::pack::WidgetState;
pub(super) use crate::tui::packs::cpu::render;
pub(super) use crate::tui::packs::testkit::*;
pub(super) use ratatui::backend::TestBackend;
pub(super) use ratatui::layout::Rect;
pub(super) use ratatui::Terminal;
pub(super) use serde_json::json;
pub(super) use std::collections::VecDeque;
pub(super) use xtop_addon_api::model::CpuInfo;

pub(super) fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`cpu` failed to render: {e}"));
}

pub(super) fn flat_history(cpus: &[CpuInfo], value: f64) -> Vec<VecDeque<(f64, f64)>> {
    cpus.iter()
        .map(|_| (0..10).map(|t| (t as f64, value)).collect())
        .collect()
}

pub(super) fn row_with<'a>(rows: &'a [String], needle: &str) -> &'a str {
    rows.iter()
        .find(|row| row.contains(needle))
        .map(String::as_str)
        .unwrap_or_else(|| panic!("row containing `{needle}`: {rows:?}"))
}
