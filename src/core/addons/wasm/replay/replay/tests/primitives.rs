use super::backend::{buffer_text, render};
use xtop_addon_api::widget as c;

#[test]
fn gauge_and_sparkline_render_inside_clipped_rects() {
    let list = c::DrawList {
        ops: vec![
            c::Op::Gauge {
                rect: c::Rect::new(0, 0, 10, 1),
                ratio: 1.0,
                label: Some("99%".into()),
                fg: Some([123, 216, 143]),
                bg: None,
                border: None,
            },
            c::Op::Sparkline {
                rect: c::Rect::new(0, 2, 10, 1),
                data: vec![1.0, 2.0, 3.0, 4.0],
                fg: None,
                bg: None,
            },
        ],
    };
    let buffer = render(&list, 10, 3);
    let text = buffer_text(&buffer);
    assert!(text.contains("99%"), "gauge label missing in:\n{text}");
    // Sparkline row must have at least one bar glyph.
    assert!(
        text.contains('▁') || text.contains('▂') || text.contains('▃') || text.contains('█'),
        "sparkline bars missing in:\n{text}"
    );
}
