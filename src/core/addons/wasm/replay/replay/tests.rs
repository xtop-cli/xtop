//! Replay tests against ratatui's `TestBackend`.

use super::replay;
use crate::core::addons::contract::widget as c;

fn render(list: &c::DrawList, width: u16, height: u16) -> ratatui::buffer::Buffer {
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|f| {
            let area = f.area();
            replay(f, area, list);
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

fn buffer_text(buffer: &ratatui::buffer::Buffer) -> String {
    let mut out = String::new();
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            if let Some(cell) = buffer.cell((x, y)) {
                out.push_str(cell.symbol());
            }
        }
        out.push('\n');
    }
    out
}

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
