//! Header widget render entry point.

use crate::core::pack::glyph::{border_for, to_color};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::util::{resolved_borders, sanitize_text, ROLE_ACCENT, ROLE_DIM};
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use super::lines::build_lines;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());
    let Some(snap) = state.snapshot() else {
        return;
    };
    let load = &snap.load_avg;
    let uptime = snap.uptime;
    let mode_str = state.layout_name();
    let host = state.sys_info().hostname;
    let palette = state.theme_palette();
    let dim = to_color(palette[ROLE_DIM]);
    let accent = to_color(palette[ROLE_ACCENT]);
    let layout_color = to_color(palette[9]);
    let warn_color = to_color(palette[3]);

    let mut extras = String::new();
    if let Some(label) = state.fullscreen_label() {
        extras.push_str(&format!(" [Full: {label}]"));
    }
    if state.is_searching() {
        extras.push_str(" [/] Search");
    }

    let host_text = if host.is_empty() {
        "xtop".to_string()
    } else {
        host
    };
    let host_span = Span::styled(
        sanitize_text(&host_text),
        Style::default().fg(fg).add_modifier(Modifier::BOLD),
    );
    let theme_span = Span::styled(
        sanitize_text(state.theme_name()),
        Style::default().fg(accent),
    );
    let layout_span = Span::styled(sanitize_text(mode_str), Style::default().fg(layout_color));
    let sep = Span::styled(" │ ", Style::default().fg(dim));

    let text = build_lines(
        state,
        area,
        &host_text,
        host_span,
        theme_span,
        layout_span,
        sep,
        uptime,
        load,
        &extras,
        fg,
        dim,
        warn_color,
        palette,
    );

    let border_set = border_for(resolved_borders(state, "header", state.widget_options()));
    let p = Paragraph::new(text)
        .style(Style::default().fg(fg).bg(bg))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(border_set)
                .title("System Info"),
        )
        .wrap(Wrap { trim: true });
    f.render_widget(p, area);
}
