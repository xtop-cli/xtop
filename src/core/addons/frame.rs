//! Convert ratatui buffers to effect frames and apply effect patches.

use super::contract::{EffectCell, EffectColor, EffectFrame, EffectPatch};
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

const MODIFIERS: [(Modifier, &str); 6] = [
    (Modifier::BOLD, "Bold"),
    (Modifier::DIM, "Dim"),
    (Modifier::ITALIC, "Italic"),
    (Modifier::UNDERLINED, "Underlined"),
    (Modifier::REVERSED, "Reversed"),
    (Modifier::CROSSED_OUT, "CrossedOut"),
];

/// Snapshot one rendered buffer as an effect frame.
pub(crate) fn to_frame(buffer: &Buffer, elapsed_ms: u64) -> EffectFrame {
    let width = buffer.area.width;
    let height = buffer.area.height;
    if width == 0 || height == 0 {
        return EffectFrame {
            width,
            height,
            elapsed_ms,
            cells: Vec::new(),
        };
    }
    let stride = width as usize;
    let cells = buffer
        .content
        .iter()
        .enumerate()
        .map(|(index, cell)| EffectCell {
            x: (index % stride) as u16,
            y: (index / stride) as u16,
            symbol: cell.symbol().to_string(),
            fg: Some(effect_color(cell.fg)),
            bg: Some(effect_color(cell.bg)),
            modifiers: effect_modifiers(cell.modifier),
        })
        .collect();
    EffectFrame {
        width,
        height,
        elapsed_ms,
        cells,
    }
}

/// Overwrite the cells named by a patch; skipped cells stay untouched.
pub(crate) fn apply_patch(buffer: &mut Buffer, patch: &EffectPatch) {
    let width = buffer.area.width as usize;
    let height = buffer.area.height as usize;
    for cell in &patch.cells {
        if cell.x as usize >= width || cell.y as usize >= height {
            continue;
        }
        let Some(target) = buffer
            .content
            .get_mut(cell.y as usize * width + cell.x as usize)
        else {
            continue;
        };
        target.set_symbol(&cell.symbol);
        if let Some(fg) = cell.fg {
            target.fg = ratatui_color(fg);
        }
        if let Some(bg) = cell.bg {
            target.bg = ratatui_color(bg);
        }
        target.modifier = cell
            .modifiers
            .iter()
            .fold(Modifier::empty(), |acc, name| acc | ratatui_modifier(name));
    }
}

fn effect_modifiers(modifier: Modifier) -> Vec<String> {
    MODIFIERS
        .iter()
        .filter(|(flag, _)| modifier.contains(*flag))
        .map(|(_, name)| (*name).to_string())
        .collect()
}

fn ratatui_modifier(name: &str) -> Modifier {
    MODIFIERS
        .iter()
        .find(|(_, candidate)| candidate.eq_ignore_ascii_case(name))
        .map(|(flag, _)| *flag)
        .unwrap_or_default()
}

fn effect_color(color: Color) -> EffectColor {
    match color {
        Color::Reset => EffectColor::Reset,
        Color::Indexed(index) => EffectColor::Indexed(index),
        Color::Rgb(r, g, b) => EffectColor::Rgb(r, g, b),
        Color::Black => EffectColor::Indexed(0),
        Color::Red => EffectColor::Indexed(1),
        Color::Green => EffectColor::Indexed(2),
        Color::Yellow => EffectColor::Indexed(3),
        Color::Blue => EffectColor::Indexed(4),
        Color::Magenta => EffectColor::Indexed(5),
        Color::Cyan => EffectColor::Indexed(6),
        Color::Gray => EffectColor::Indexed(7),
        Color::DarkGray => EffectColor::Indexed(8),
        Color::LightRed => EffectColor::Indexed(9),
        Color::LightGreen => EffectColor::Indexed(10),
        Color::LightYellow => EffectColor::Indexed(11),
        Color::LightBlue => EffectColor::Indexed(12),
        Color::LightMagenta => EffectColor::Indexed(13),
        Color::LightCyan => EffectColor::Indexed(14),
        Color::White => EffectColor::Indexed(15),
    }
}

fn ratatui_color(color: EffectColor) -> Color {
    match color {
        EffectColor::Reset => Color::Reset,
        EffectColor::Indexed(index) => Color::Indexed(index),
        EffectColor::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
