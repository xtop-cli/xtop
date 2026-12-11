//! Effect frame conversion and patch application tests.

use crate::core::addons::contract::{EffectCell, EffectColor, EffectPatch};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

use super::{apply_patch, to_frame};

fn buffer() -> Buffer {
    let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
    buffer.content[0].set_symbol("A");
    buffer.content[0].fg = Color::Red;
    buffer.content[0].bg = Color::Rgb(1, 2, 3);
    buffer.content[0].modifier = Modifier::BOLD | Modifier::ITALIC;
    buffer.content[1].set_symbol("B");
    buffer.content[1].fg = Color::Indexed(7);
    buffer
}

#[test]
fn buffer_to_frame_keeps_symbols_colors_and_modifiers() {
    let frame = to_frame(&buffer(), 42);
    assert_eq!(frame.width, 2);
    assert_eq!(frame.height, 1);
    assert_eq!(frame.elapsed_ms, 42);
    assert_eq!(frame.cells.len(), 2);
    assert_eq!(frame.cells[0].x, 0);
    assert_eq!(frame.cells[0].symbol, "A");
    assert_eq!(frame.cells[0].fg, Some(EffectColor::Indexed(1)));
    assert_eq!(frame.cells[0].bg, Some(EffectColor::Rgb(1, 2, 3)));
    assert_eq!(frame.cells[0].modifiers, ["Bold", "Italic"]);
    assert_eq!(frame.cells[1].x, 1);
    assert_eq!(frame.cells[1].fg, Some(EffectColor::Indexed(7)));
}

#[test]
fn patch_overwrites_cells_and_ignores_out_of_bounds() {
    let mut buffer = buffer();
    let patch = EffectPatch {
        cells: vec![
            EffectCell {
                x: 0,
                y: 0,
                symbol: "X".to_string(),
                fg: Some(EffectColor::Reset),
                bg: Some(EffectColor::Indexed(3)),
                modifiers: vec!["Bold".to_string(), "CrossedOut".to_string()],
            },
            EffectCell {
                x: 9,
                y: 0,
                symbol: "!".to_string(),
                fg: None,
                bg: None,
                modifiers: Vec::new(),
            },
        ],
    };
    apply_patch(&mut buffer, &patch);
    assert_eq!(buffer.content[0].symbol(), "X");
    assert_eq!(buffer.content[0].fg, Color::Reset);
    assert_eq!(buffer.content[0].bg, Color::Indexed(3));
    assert_eq!(
        buffer.content[0].modifier,
        Modifier::BOLD | Modifier::CROSSED_OUT
    );
    assert_eq!(buffer.content[1].symbol(), "B");
}

#[test]
fn empty_patch_is_a_no_op() {
    let mut buffer = buffer();
    let before = buffer.clone();
    apply_patch(&mut buffer, &EffectPatch::default());
    assert_eq!(buffer, before);
}

#[test]
fn empty_modifier_list_clears_modifiers() {
    let mut buffer = buffer();
    let patch = EffectPatch {
        cells: vec![EffectCell {
            x: 0,
            y: 0,
            symbol: "A".to_string(),
            fg: None,
            bg: None,
            modifiers: Vec::new(),
        }],
    };
    apply_patch(&mut buffer, &patch);
    assert_eq!(buffer.content[0].modifier, Modifier::empty());
}
