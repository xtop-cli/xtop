use super::backend::{buffer_text, render};
use xtop_addon_api::widget as c;

#[test]
fn chart_renders_a_dataset_line() {
    let list = c::DrawList {
        ops: vec![c::Op::Chart {
            rect: c::Rect::full(20, 8),
            datasets: vec![c::Dataset {
                name: "cpu".into(),
                points: vec![[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]],
                color: Some([252, 97, 141]),
            }],
            x_bounds: Some([0.0, 2.0]),
            y_bounds: Some([0.0, 2.0]),
            border: Some(c::Border::Native),
            fg: None,
            bg: None,
            marker: c::Marker::Braille,
        }],
    };
    let buffer = render(&list, 20, 8);
    let text = buffer_text(&buffer);
    assert!(
        text.contains('⡀') || text.contains('⣀') || text.contains('⠉') || text.contains('⠤'),
        "braille line missing in:\n{text}"
    );
}
