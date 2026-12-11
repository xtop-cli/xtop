//! Command palette widget: themes/layouts quick selection.
//!
//! Kernel-owned chrome (DR-UX3): title and border use the accent role and
//! the border glyph set follows the global `style.borders` choice, so the
//! palette keeps the same look as widget frames and the help overlay.

use crate::core::render::glyph::{border_for, to_color};
use crate::core::state::palette::popup_area;
use crate::core::state::{AppState, PalettePage};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

pub fn render(f: &mut Frame, state: &AppState, area: Rect) {
    let fg = to_color(*state.current_theme.fg());
    let bg = to_color(*state.current_theme.bg());
    let accent = to_color(*state.current_theme.accent());

    let popup = popup_area(area);
    // Clear only the popup: the live dashboard stays visible around it, but
    // never shows through the input row or the list.
    f.render_widget(Clear, popup);
    let title = state.palette.title();
    let block = Block::default()
        .title(Line::from(vec![Span::styled(
            format!(" {title} "),
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )]))
        .borders(Borders::ALL)
        .border_set(border_for(state.style.borders))
        .border_style(Style::default().fg(accent))
        .style(Style::default().fg(fg).bg(bg));
    let inner = block.inner(popup);
    f.render_widget(block, popup);

    let hint = match state.palette.page {
        PalettePage::Main => " Command bar · type to filter · ↑↓ · Enter · Esc closes",
        PalettePage::Addons => " Addons · Enter open/apply/preview · click a row · Esc back",
        PalettePage::AddonActions => " Actions · Enter run · type to filter · custom at end",
        PalettePage::Effects => " Effects apply live · Enter select · Esc back",
        PalettePage::Widgets => " Widgets · Enter preview fullscreen · Esc back",
        PalettePage::Plugins => " Plugins · Enter enable/disable · Esc/Bksp back",
        PalettePage::Themes | PalettePage::Layouts => " Filter · Enter select · Esc/Bksp back",
    };
    let input_label = match state.palette.page {
        PalettePage::Main => "Command",
        PalettePage::Addons => "Addon",
        PalettePage::AddonActions => "Action",
        PalettePage::Effects => "Effect",
        PalettePage::Widgets => "Widget",
        PalettePage::Themes => "Theme",
        PalettePage::Layouts => "Layout",
        PalettePage::Plugins => "Plugin",
    };

    let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).split(inner);
    let search_area = chunks[0];
    let input_text = if state.palette.query.is_empty() {
        format!(" {}_", hint)
    } else {
        format!(" {}: {}", input_label, state.palette.query)
    };
    let input = Paragraph::new(input_text.as_str())
        .style(Style::default().fg(accent).bg(bg))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(accent)),
        );
    f.render_widget(input, search_area);

    let list_area = chunks[1];

    let items: Vec<ListItem> = state
        .palette
        .filtered
        .iter()
        .map(|&entry_idx| {
            let entry = &state.palette.entries[entry_idx];
            ListItem::new(entry.label.as_str()).style(Style::default().fg(fg).bg(bg))
        })
        .collect();

    let mut list_state = ListState::default();
    list_state.select(Some(state.palette.selected));

    let list = List::new(items)
        .highlight_style(Style::default().fg(bg).bg(fg).add_modifier(Modifier::BOLD))
        .highlight_symbol("▸ ");
    f.render_stateful_widget(list, list_area, &mut list_state);
}
