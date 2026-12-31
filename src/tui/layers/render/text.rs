//! Text node: positioned spans with theme styles, alignment and wrapping.

use ratatui::layout::Rect;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Paragraph, Widget, Wrap};
use ratatui::Frame;
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{TextNode, TextSpan};
use xtop_layer_api::LayerTheme;

use super::super::styles;

pub(super) fn render(f: &mut Frame, area: Rect, node: &TextNode, theme: &LayerTheme) {
    let base = styles::scene_style(node.style.as_ref(), theme);
    let lines = build_lines(&node.spans, base, theme);
    let mut paragraph = Paragraph::new(Text::from(lines))
        .style(base)
        .alignment(alignment(node.align));
    if node.wrap {
        paragraph = paragraph.wrap(Wrap { trim: false });
    }
    paragraph.render(area, f.buffer_mut());
}

fn alignment(align: Align) -> ratatui::layout::Alignment {
    match align {
        Align::Left => ratatui::layout::Alignment::Left,
        Align::Center => ratatui::layout::Alignment::Center,
        Align::Right => ratatui::layout::Alignment::Right,
    }
}

fn build_lines(
    spans: &[TextSpan],
    base: ratatui::style::Style,
    theme: &LayerTheme,
) -> Vec<Line<'static>> {
    let mut lines = vec![Vec::new()];
    for span in spans {
        let style = match &span.style {
            Some(style) => styles::scene_style(Some(style), theme),
            None => base,
        };
        for (index, part) in span.text.split('\n').enumerate() {
            if index > 0 {
                lines.push(Vec::new());
            }
            if !part.is_empty() {
                lines
                    .last_mut()
                    .expect("at least one line")
                    .push(Span::styled(part.to_string(), style));
            }
        }
    }
    lines.into_iter().map(Line::from).collect()
}
