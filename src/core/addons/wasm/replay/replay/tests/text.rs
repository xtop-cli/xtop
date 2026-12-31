use super::backend::{buffer_text, render};
use xtop_addon_api::widget as c;

#[test]
fn text_renders_styled_spans() {
    let list = c::DrawList {
        ops: vec![c::Op::Text {
            rect: c::Rect::full(20, 1),
            spans: vec![
                c::Span::new("CPU "),
                c::Span::new("42%").fg([123, 216, 143]).bold(),
            ],
            align: c::Align::Left,
            wrap: false,
        }],
    };
    let buffer = render(&list, 20, 1);
    let text = buffer_text(&buffer);
    assert!(text.contains("CPU 42%"), "text missing in:\n{text}");
}

#[test]
fn text_spans_split_on_newlines() {
    let list = c::DrawList {
        ops: vec![c::Op::Text {
            rect: c::Rect::full(20, 3),
            spans: vec![c::Span::new("one\ntwo")],
            align: c::Align::Left,
            wrap: false,
        }],
    };
    let buffer = render(&list, 20, 3);
    let text = buffer_text(&buffer);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("one"), "first line: {text}");
    assert!(lines[1].starts_with("two"), "second line: {text}");
}
