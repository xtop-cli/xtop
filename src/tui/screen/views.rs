use crate::core::pack::glyph::to_color;
use crate::core::state::{AppState, FullScreenWidget};
use crate::tui::layout::render_named;
use ratatui::prelude::*;
use ratatui::Frame;

use super::plugins::{current_widget_options, plugin_widgets};

pub(super) fn render_too_small(f: &mut Frame, state: &AppState, area: Rect) {
    use ratatui::widgets::Paragraph;
    let fg = to_color(*state.current_theme.fg());
    let text = Paragraph::new("Terminal too small\nMinimum: 40x8").style(Style::default().fg(fg));
    f.render_widget(text, area);
}

pub(super) fn render_fullscreen(f: &mut Frame, state: &mut AppState, area: Rect) {
    let name = fullscreen_widget_name(state.full_screen_widget);
    render_widget_fullscreen(f, state, area, name);
}

/// Render one widget by name with the shared header. Used by fullscreen and
/// by installed-widget previews; unknown names get a clear message.
pub(super) fn render_widget_fullscreen(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    name: &str,
) {
    let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).split(area);
    let pw = plugin_widgets(state);
    let header_options = current_widget_options(state, "header");
    render_named(f, state, "header", chunks[0], &pw, header_options.as_ref());
    let widget_options = current_widget_options(state, name);
    if !render_named(f, state, name, chunks[1], &pw, widget_options.as_ref()) {
        let text = format!("No widget registered for '{name}'\nEsc or click to close preview");
        let fg = to_color(*state.current_theme.fg());
        let p = ratatui::widgets::Paragraph::new(text).style(Style::default().fg(fg));
        f.render_widget(p, chunks[1]);
    }
}

fn fullscreen_widget_name(w: FullScreenWidget) -> &'static str {
    match w {
        FullScreenWidget::Cpu => "cpu",
        FullScreenWidget::Memory => "memory",
        FullScreenWidget::Storage => "storage",
        FullScreenWidget::Network => "network",
        FullScreenWidget::Processes => "processes",
        FullScreenWidget::DiskIO => "disk_io",
        FullScreenWidget::Gpu => "gpu",
        FullScreenWidget::Battery => "battery",
        FullScreenWidget::None => "cpu",
    }
}

pub(super) fn render_minimal(f: &mut Frame, state: &mut AppState, area: Rect) {
    // The minimal view is the native base widget over the whole area: it
    // already has a compact 40x8 layout, so no header/cpu/memory fragments
    // are needed. A plugin that registers `base` keeps precedence through
    // `render_named`; the direct native render is the defensive fallback.
    let pw = plugin_widgets(state);
    let options = current_widget_options(state, "base");
    if !render_named(f, state, "base", area, &pw, options.as_ref()) {
        crate::tui::base::render(f, state, area);
    }
}
