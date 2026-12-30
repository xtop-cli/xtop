use crate::core::pack::glyph::{border_for, to_color};
use crate::core::state::AppState;
use ratatui::prelude::*;
use ratatui::Frame;

pub(super) fn render_addon_action_overlay(f: &mut Frame, state: &AppState, area: Rect) {
    use ratatui::widgets::{Block, Borders, Clear, Paragraph};
    let fg = to_color(*state.current_theme.fg());
    let bg = to_color(*state.current_theme.bg());
    let accent = to_color(*state.current_theme.accent());
    let id = state
        .addon_target
        .as_ref()
        .map(|(_, id)| id.as_str())
        .unwrap_or("addon");
    let text = format!(
        " action [params] for {id}: {}_\n empty params are allowed; Esc cancels",
        state.addon_input
    );
    let width = 72.min(area.width.saturating_sub(4)).max(20);
    let height = 4.min(area.height.saturating_sub(2)).max(3);
    let overlay_area = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(border_for(state.style.borders))
        .border_style(Style::default().fg(accent))
        .title(Line::from(Span::styled(
            " Custom addon action ",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )))
        .style(Style::default().fg(fg).bg(bg));
    f.render_widget(Clear, overlay_area);
    f.render_widget(Paragraph::new(text).block(block), overlay_area);
}
