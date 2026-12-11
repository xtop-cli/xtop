//! Exhaustive wire-value checks: adding a variant breaks compilation here.

use crate::core::addons::contract::widget::*;

fn op_tag(op: &Op) -> &'static str {
    match op {
        Op::Block { .. } => "block",
        Op::Text { .. } => "text",
        Op::Gauge { .. } => "gauge",
        Op::Bar { .. } => "bar",
        Op::Sparkline { .. } => "sparkline",
        Op::Chart { .. } => "chart",
    }
}

fn border_wire(border: Border) -> &'static str {
    match border {
        Border::Native => "native",
        Border::Rounded => "rounded",
        Border::Double => "double",
        Border::Plain => "plain",
        Border::Ascii => "ascii",
    }
}

fn align_wire(align: Align) -> &'static str {
    match align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    }
}

fn marker_wire(marker: Marker) -> &'static str {
    match marker {
        Marker::Braille => "braille",
        Marker::Dot => "dot",
        Marker::Block => "block",
        Marker::HalfBlock => "half_block",
        Marker::Bar => "bar",
    }
}

fn rect() -> Rect {
    Rect::full(10, 5)
}

fn op_samples() -> Vec<Op> {
    vec![
        Op::Block {
            rect: rect(),
            border: Border::Native,
            title: None,
            fg: None,
            bg: None,
        },
        Op::Text {
            rect: rect(),
            spans: vec![Span::new("text")],
            align: Align::Left,
            wrap: false,
        },
        Op::Gauge {
            rect: rect(),
            ratio: 0.5,
            label: None,
            fg: None,
            bg: None,
            border: None,
        },
        Op::Bar {
            rect: rect(),
            ratio: 0.5,
            label: None,
            fg: None,
            bg: None,
            border: None,
        },
        Op::Sparkline {
            rect: rect(),
            data: vec![1.0],
            fg: None,
            bg: None,
        },
        Op::Chart {
            rect: rect(),
            datasets: vec![Dataset {
                name: "d".into(),
                points: vec![[0.0, 1.0]],
                color: None,
            }],
            x_bounds: None,
            y_bounds: None,
            border: None,
            fg: None,
            bg: None,
            marker: Marker::Braille,
        },
    ]
}

#[test]
fn op_variants_use_snake_case_tags() {
    for op in op_samples() {
        let value = serde_json::to_value(&op).unwrap();
        assert_eq!(value["op"], op_tag(&op));
    }
}

#[test]
fn enum_variants_use_snake_case_wire_values() {
    for border in [
        Border::Native,
        Border::Rounded,
        Border::Double,
        Border::Plain,
        Border::Ascii,
    ] {
        let wire = serde_json::to_string(&border).unwrap();
        assert_eq!(wire, format!("\"{}\"", border_wire(border)));
    }
    for align in [Align::Left, Align::Center, Align::Right] {
        let wire = serde_json::to_string(&align).unwrap();
        assert_eq!(wire, format!("\"{}\"", align_wire(align)));
    }
    for marker in [
        Marker::Braille,
        Marker::Dot,
        Marker::Block,
        Marker::HalfBlock,
        Marker::Bar,
    ] {
        let wire = serde_json::to_string(&marker).unwrap();
        assert_eq!(wire, format!("\"{}\"", marker_wire(marker)));
    }
}

#[test]
fn color_is_a_24_bit_rgb_triple() {
    let color: Color = [255, 128, 0];
    assert_eq!(serde_json::to_string(&color).unwrap(), "[255,128,0]");
    assert_eq!(ABI_VERSION, "1");
}
