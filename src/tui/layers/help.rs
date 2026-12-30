//! In-TUI layer help overlay listing actions, commands, config and runtime.

use ratatui::layout::Rect;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Widget, Wrap};
use ratatui::Frame;
use xtop_addon_api::widget::Border;
use xtop_layer_api::scene::ThemeColor;
use xtop_layer_api::{LayerDescription, LayerTheme};

use crate::core::layers::InstalledLayer;

use super::styles;

pub(super) fn render(
    f: &mut Frame,
    area: Rect,
    installed: &InstalledLayer,
    description: &LayerDescription,
    theme: &LayerTheme,
) {
    if area.width < 8 || area.height < 4 {
        return;
    }
    let lines = build_lines(description);
    let width = area.width.saturating_sub(4).min(72);
    let height = (lines.len() as u16 + 2).min(area.height.saturating_sub(2));
    let rect = Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    };
    Clear.render(rect, f.buffer_mut());
    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(styles::border_set(Some(Border::Rounded)))
        .border_style(styles::role(theme, ThemeColor::Accent))
        .style(styles::base(theme))
        .title(Line::from(format!(" {} help ", installed.manifest.name)));
    let inner = block.inner(rect);
    block.render(rect, f.buffer_mut());
    Paragraph::new(Text::from(lines))
        .style(styles::base(theme))
        .wrap(Wrap { trim: false })
        .render(inner, f.buffer_mut());
}

fn build_lines(description: &LayerDescription) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::from(format!("{} {}", description.name, description.version)),
        Line::from(description.description.clone()),
        Line::from(""),
        Line::from("Controls: ? toggle help · q/esc quit · ctrl+c quit"),
    ];
    if !description.actions.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from("Actions:"));
        for action in &description.actions {
            let keys = if action.keys.is_empty() {
                "-".to_string()
            } else {
                action.keys.join(", ")
            };
            lines.push(Line::from(format!(
                "  {:<16} {:<8} {}",
                action.id, keys, action.title
            )));
        }
    }
    if !description.commands.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from("Commands (xtop <layer> <command> --help):"));
        for command in &description.commands {
            lines.push(Line::from(format!(
                "  {:<16} {}",
                command.name, command.description
            )));
        }
    }
    if !description.config.fields.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from("Config keys:"));
        for field in &description.config.fields {
            lines.push(Line::from(format!(
                "  {:<20} {}",
                field.key, field.description
            )));
        }
    }
    lines
}
