use crate::core::pack::glyph::to_color;
use crate::core::state::AppState;
use ratatui::prelude::*;
use ratatui::Frame;

pub(super) fn render_notice(f: &mut Frame, state: &AppState, area: Rect) {
    use ratatui::widgets::{Clear, Paragraph};
    let Some(notice) = state.notice.as_deref() else {
        return;
    };
    let fg = to_color(*state.current_theme.bg());
    let bg = to_color(*state.current_theme.accent());
    let text = format!(" {notice} ");
    let width = area.width.min(80);
    let notice_area = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(1),
        width,
        height: 1,
    };
    f.render_widget(Clear, notice_area);
    f.render_widget(
        Paragraph::new(text).style(Style::default().fg(fg).bg(bg)),
        notice_area,
    );
}
