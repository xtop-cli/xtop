use super::*;
use crate::core::pack::WidgetState;
use crate::tui::packs::testkit::*;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use ratatui::Terminal;
use serde_json::json;

fn draw(term: &mut Terminal<TestBackend>, state: &dyn WidgetState, area: Rect) {
    term.draw(|frame| render(frame, state, area))
        .unwrap_or_else(|e| panic!("`header` failed to render: {e}"));
}

#[test]
fn every_widget_honors_node_level_borders_and_charset_keys() {
    // header block respects the borders option too.
    let state = TinyState::empty().with_options(json!({ "borders": "double" }));
    let mut term = terminal(60, 5);
    draw(&mut term, &state, Rect::new(0, 0, 60, 5));
    assert!(all_text(&term).contains('╔'), "double border on header");
}
