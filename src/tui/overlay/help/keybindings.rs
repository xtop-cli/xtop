use crate::core::state::AppState;
use ratatui::prelude::*;

pub(super) fn keybinding_lines(state: &AppState, accent: Color, dim: Color) -> Vec<Line<'static>> {
    let kb = &state.keybindings;
    let mut text = vec![
        Line::from(""),
        Line::from(vec![Span::styled(
            "  Keybindings",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  ─────────────────────────────────────────────",
            Style::default().fg(dim),
        )]),
    ];
    push_key(&mut text, "Quit", &kb.quit, accent);
    push_key(&mut text, "Help", &kb.help, accent);
    text.push(Line::from(""));
    push_key(&mut text, "Next theme", &kb.next_theme, accent);
    push_key(&mut text, "Previous theme", &kb.prev_theme, accent);
    push_key(&mut text, "Next layout", &kb.next_layout, accent);
    push_key(
        &mut text,
        "Toggle fullscreen",
        &kb.toggle_fullscreen,
        accent,
    );
    push_key(&mut text, "Cycle fullscreen", &kb.cycle_fullscreen, accent);
    text.push(Line::from(""));
    push_key(&mut text, "Filter processes", &kb.search, accent);
    push_key(&mut text, "Command bar", &kb.command_palette, accent);
    push_key(&mut text, "Cancel", &kb.cancel, accent);
    text.push(Line::from(""));
    push_key(&mut text, "Kill process", &kb.kill_process, accent);
    push_key(&mut text, "Select up", &kb.process_up, accent);
    push_key(&mut text, "Select down", &kb.process_down, accent);
    push_key(&mut text, "Cycle sort", &kb.cycle_sort, accent);
    text.push(Line::from(vec![Span::styled(
        "    first press flips the current column (▼ -> ▲); the next press\n\
         \x20   moves to the next column, descending first (CPU% -> Mem -> PID -> Name)",
        Style::default().fg(dim),
    )]));
    text
}

fn push_key(text: &mut Vec<Line<'static>>, action: &str, keys: &[String], accent: Color) {
    let rendered = if keys.is_empty() {
        "(unbound)".to_string()
    } else {
        keys.join(", ")
    };
    text.push(Line::from(vec![
        Span::styled(format!("  {rendered:<12}"), Style::default().fg(accent)),
        Span::raw(action.to_string()),
    ]));
}
