//! Single-column and multi-column temperature cells.

use crate::core::pack::glyph::to_color;
use crate::tui::packs::shared::util::{block_bar, truncate_chars, Painter, ROLE_FG};
use ratatui::prelude::*;

use super::layout::{BAR_HOT_C, TEMP_CELL};

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_single_cell(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    inner: Rect,
    x0: u16,
    ry: u16,
    label: &str,
    value: &str,
    t: f32,
    ramp: Color,
) {
    // `CPU0 47°` plus a ramp bar filling the row when wide enough.
    let label_room = (inner.x + inner.width).saturating_sub(x0);
    let label = truncate_chars(label, label_room as usize);
    let value = value.to_string();
    painter.text(
        x0,
        ry,
        &label,
        Style::default().fg(to_color(palette[ROLE_FG])),
    );
    let mut used = label.len() as u16;
    let room_after = (inner.x + inner.width).saturating_sub(x0 + used);
    if room_after > 0 {
        // The value is right-aligned in its slot and degrades by
        // truncation (never past the frame).
        let value_room = room_after.min(TEMP_CELL);
        let value = if value.len() as u16 > room_after {
            truncate_chars(&value, room_after as usize)
        } else {
            value
        };
        let x_value = x0 + used + value_room.saturating_sub(value.len() as u16);
        painter.text(
            x_value,
            ry,
            &value,
            Style::default().fg(ramp).add_modifier(Modifier::BOLD),
        );
        used += value_room + 1;
    }
    let bar_w = (inner.x + inner.width).saturating_sub(x0 + used);
    if bar_w >= 3 {
        block_bar(
            painter,
            x0 + used,
            ry,
            bar_w,
            (t / BAR_HOT_C * 100.0) as f64,
            Style::default().fg(ramp),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_grid_cell(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    x0: u16,
    ry: u16,
    label: &str,
    value: &str,
    room: u16,
    ramp: Color,
) {
    let label = truncate_chars(label, room as usize);
    painter.text(
        x0,
        ry,
        &label,
        Style::default().fg(to_color(palette[ROLE_FG])),
    );
    let x_temp = x0 + label.len() as u16 + 1;
    painter.text(
        x_temp,
        ry,
        value,
        Style::default().fg(ramp).add_modifier(Modifier::BOLD),
    );
}
