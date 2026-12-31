use crate::core::pack::glyph::{border_for, to_color};
use crate::core::state::AppState;
use ratatui::prelude::*;
use ratatui::Frame;

pub(super) fn render_search_overlay(f: &mut Frame, state: &AppState, area: Rect) {
    use ratatui::widgets::{Block, Borders, Clear, Paragraph};
    let fg = to_color(*state.current_theme.fg());
    let bg = to_color(*state.current_theme.bg());
    let accent = to_color(*state.current_theme.accent());
    let search_text = format!("Filter: {}_", state.search_query);
    let overlay = Paragraph::new(search_text)
        .style(Style::default().fg(fg).bg(bg))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(border_for(state.style.borders))
                .border_style(Style::default().fg(accent))
                .title(Line::from(vec![Span::styled(
                    " Search Processes ",
                    Style::default().fg(accent).add_modifier(Modifier::BOLD),
                )])),
        );
    let overlay_area = Rect {
        x: area.width.saturating_sub(40) / 2,
        y: area.height.saturating_sub(5) / 2,
        width: 40.min(area.width),
        height: 3.min(area.height),
    };
    f.render_widget(Clear, overlay_area);
    f.render_widget(overlay, overlay_area);
}
