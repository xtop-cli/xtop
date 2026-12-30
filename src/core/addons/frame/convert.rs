use ratatui::buffer::Buffer;

use xtop_addon_api::{EffectCell, EffectFrame};

use super::color::effect_color;
use super::modifier::effect_modifiers;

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
