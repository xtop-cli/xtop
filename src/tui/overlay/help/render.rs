use crate::core::pack::glyph::{border_for, to_color};
use crate::core::state::AppState;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use super::keybindings::keybinding_lines;
use super::layouts::layout_lines;

pub fn render(f: &mut Frame, state: &AppState, area: Rect) {
    let fg = to_color(*state.current_theme.fg());
    let bg = to_color(*state.current_theme.bg());
    let accent = to_color(*state.current_theme.accent());
    let dim = to_color(*state.current_theme.dim());

    let mut text = keybinding_lines(state, accent, dim);
    text.extend(layout_lines(state, accent, dim));

    let block = Block::default()
        .title(Line::from(vec![Span::styled(
            " Help ",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )]))
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_set(border_for(state.style.borders))
        .border_style(Style::default().fg(accent))
        .style(Style::default().fg(fg).bg(bg));
    let p = Paragraph::new(text)
        .block(block)
        .style(Style::default().fg(fg).bg(bg))
        .wrap(Wrap { trim: false });
    f.render_widget(p, area);
}
