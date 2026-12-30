use super::style::style_for;
use ratatui::prelude::*;
use ratatui::widgets::{Paragraph, Wrap};
use xtop_addon_api::widget as c;

pub(crate) fn text(f: &mut Frame, area: Rect, spans: &[c::Span], align: c::Align, wrap: bool) {
    if spans.is_empty() {
        return;
    }
    let mut paragraph = Paragraph::new(spans_to_text(spans)).alignment(alignment_for(align));
    if wrap {
        paragraph = paragraph.wrap(Wrap { trim: false });
    }
    f.render_widget(paragraph, area);
}

fn to_span(span: &c::Span) -> Span<'static> {
    let mut style = style_for(span.fg, span.bg);
    if span.bold {
        style = style.bold();
    }
    if span.italic {
        style = style.italic();
    }
    if span.underlined {
        style = style.underlined();
    }
    if span.dim {
        style = style.dim();
    }
    Span::styled(span.text.clone(), style)
}

/// Flatten contract spans into a ratatui [`Text`], splitting on `\n` so a
/// guest can draw a multi-line block with a single text op.
fn spans_to_text(spans: &[c::Span]) -> Text<'static> {
    let mut lines: Vec<Line<'static>> = vec![Line::default()];
    for span in spans {
        let mut parts = span.text.split('\n').peekable();
        while let Some(part) = parts.next() {
            if !part.is_empty() {
                let mut styled = to_span(span);
                styled.content = part.to_string().into();
                if let Some(line) = lines.last_mut() {
                    line.spans.push(styled);
                }
            }
            if parts.peek().is_some() {
                lines.push(Line::default());
            }
        }
    }
    Text::from(lines)
}

fn alignment_for(align: c::Align) -> Alignment {
    match align {
        c::Align::Left => Alignment::Left,
        c::Align::Center => Alignment::Center,
        c::Align::Right => Alignment::Right,
    }
}
