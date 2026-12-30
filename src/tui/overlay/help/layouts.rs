use crate::core::state::AppState;
use ratatui::prelude::*;

pub(super) fn layout_lines(state: &AppState, accent: Color, dim: Color) -> Vec<Line<'static>> {
    vec![
        Line::from(""),
        Line::from(vec![Span::styled(
            "  ─────────────────────────────────────────────",
            Style::default().fg(dim),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  Layouts",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        )]),
        Line::from(format!("    Current: {}", state.current_layout_name())),
        Line::from("    Embedded: Base (native sinf interface)"),
        Line::from("    Addon modes: Dashboard | Vertical | Horizontal | CPU Focus"),
        Line::from("    Memory Focus | Network Focus | Process Focus"),
        Line::from("    Presets: Detail Dashboard | Detail Network | Detail Processes"),
        Line::from(format!(
            "    + custom layouts from {}/",
            crate::core::config::config_dir().join("layouts").display()
        )),
        Line::from(""),
        Line::from("  https://github.com/xtop-cli/xtop"),
    ]
}
