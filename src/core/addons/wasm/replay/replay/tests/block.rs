use super::backend::{buffer_text, render};
use xtop_addon_api::widget as c;

#[test]
fn block_renders_border_and_title() {
    let list = c::DrawList {
        ops: vec![c::Op::Block {
            rect: c::Rect::full(20, 4),
            border: c::Border::Rounded,
            title: Some("Hello".into()),
            fg: None,
            bg: None,
        }],
    };
    let buffer = render(&list, 20, 4);
    let text = buffer_text(&buffer);
    assert!(text.contains("Hello"), "title missing in:\n{text}");
    assert!(text.contains('╭'), "rounded border missing in:\n{text}");
}

#[test]
fn oversized_rects_are_clipped_to_the_widget_area() {
    let list = c::DrawList {
        ops: vec![c::Op::Block {
            rect: c::Rect::new(5, 5, 100, 100),
            border: c::Border::Plain,
            title: None,
            fg: None,
            bg: None,
        }],
    };
    // Must not panic and must draw the visible part only.
    let buffer = render(&list, 10, 10);
    let text = buffer_text(&buffer);
    assert!(text.contains('+'), "ascii border missing in:\n{text}");
}
