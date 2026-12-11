//! Screen renderer: dispatches to layouts, fullscreen, overlays and the
//! minimal view. Data widgets are drawn through the widget packs resolved by
//! the engine; overlays (help/palette) are kernel-owned.

use crate::core::layout::{detect_effective_layout, EffectiveLayout};
use crate::core::plugin_contract::PluginWidget;
use crate::core::render::glyph::{border_for, to_color};
use crate::core::state::{AppState, FullScreenWidget, InputMode};
use crate::tui::layout::{render_layout, render_named, widget_node_options};
use crate::tui::overlay::{help, palette};
use ratatui::prelude::*;
use ratatui::Frame;
use std::collections::HashMap;

/// Build a plugin widget lookup map from AppState.
///
/// Plugin renderers only see [`HostState`](crate::core::plugin_contract::HostState);
/// they keep precedence over every pack.
fn plugin_widgets(state: &AppState) -> HashMap<String, PluginWidget> {
    let mut map: HashMap<String, PluginWidget> = HashMap::new();
    for reg in &state.plugin_widgets {
        // `PluginWidget` is not `Clone` by contract; the render closure
        // (an `Arc`) is, so rebuild a lightweight copy per frame.
        map.insert(
            reg.name.clone(),
            PluginWidget {
                name: reg.name.clone(),
                render: reg.render.clone(),
            },
        );
    }
    map
}

/// Options of the first widget node named `name` in the current layout
/// (DR-UX1). Fullscreen/minimal widgets are rendered by name, so their
/// display options come from the layout they would render under; `None`
/// when the current layout has no such node (default behavior).
fn current_widget_options(state: &AppState, name: &str) -> Option<serde_json::Value> {
    widget_node_options(&state.current_layout().root, name).cloned()
}

pub fn render(f: &mut Frame, state: &mut AppState) {
    let area = f.area();

    if area.width < 40 || area.height < 8 {
        render_too_small(f, state, area);
        return;
    }

    if state.show_help {
        help::render(f, state, area);
        return;
    }

    if let Some(name) = state.preview_widget.clone() {
        render_widget_fullscreen(f, state, area, &name);
    } else if state.full_screen_widget != FullScreenWidget::None {
        render_fullscreen(f, state, area);
    } else {
        let mode = detect_effective_layout(area.width, area.height, state.layout_mode);
        let pw = plugin_widgets(state);

        if mode == EffectiveLayout::Minimal {
            render_minimal(f, state, area);
        } else {
            // The engine walks the layout tree while widget renderers run
            // against `state`; hand it an unaliased copy of the current layout
            // definition (small: a bounded tree of node names).
            let def = state.current_layout().clone();
            render_layout(f, state, area, &def, &pw);
        }
    }

    if state.input_mode == InputMode::Searching {
        render_search_overlay(f, state, area);
    } else if state.input_mode == InputMode::CommandPalette {
        palette::render(f, state, area);
    } else if state.input_mode == InputMode::AddonAction {
        render_addon_action_overlay(f, state, area);
    }

    if state.notice.is_some() && state.input_mode != InputMode::CommandPalette {
        render_notice(f, state, area);
    }
}

fn render_too_small(f: &mut Frame, state: &AppState, area: Rect) {
    use ratatui::widgets::Paragraph;
    let fg = to_color(*state.current_theme.fg());
    let text = Paragraph::new("Terminal too small\nMinimum: 40x8").style(Style::default().fg(fg));
    f.render_widget(text, area);
}

fn render_search_overlay(f: &mut Frame, state: &AppState, area: Rect) {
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

fn render_fullscreen(f: &mut Frame, state: &mut AppState, area: Rect) {
    let name = fullscreen_widget_name(state.full_screen_widget);
    render_widget_fullscreen(f, state, area, name);
}

/// Render one widget by name with the shared header. Used by fullscreen and
/// by installed-widget previews; unknown names get a clear message.
fn render_widget_fullscreen(f: &mut Frame, state: &mut AppState, area: Rect, name: &str) {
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

fn render_minimal(f: &mut Frame, state: &mut AppState, area: Rect) {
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

fn render_addon_action_overlay(f: &mut Frame, state: &AppState, area: Rect) {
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

fn render_notice(f: &mut Frame, state: &AppState, area: Rect) {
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
