use ratatui::backend::TestBackend;
use ratatui::Terminal;
use xtop::tui::base::render;

use super::state::TestState;

pub(crate) fn draw(state: &TestState, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).expect("test terminal");
    terminal
        .draw(|frame| render(frame, state, frame.area()))
        .expect("base widget must render");
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}
