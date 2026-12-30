//! Proportionally filled block bars.

use ratatui::style::Style;

use super::buffer::Painter;

/// The 8 block heights used for bar tips (`▁..▇`) plus the full block.
const BLOCK_TIP_CHARS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Draw a gradient bar of `width` cells filled proportionally to `pct`
/// (0–100): full `█` cells plus an 8-level partial tip so small values stay
/// visible. Cells beyond the fill are left untouched.
pub fn block_bar(painter: &mut Painter, x: u16, y: u16, width: u16, pct: f64, style: Style) {
    if width == 0 || pct <= 0.0 {
        return;
    }
    let units = width as usize * 8;
    let lit = ((pct.clamp(0.0, 100.0) / 100.0) * units as f64).round() as usize;
    let full = (lit / 8).min(width as usize);
    for k in 0..full {
        painter.put(x + k as u16, y, '█', style);
    }
    let tip = lit % 8;
    if tip > 0 && full < width as usize {
        painter.put(x + full as u16, y, BLOCK_TIP_CHARS[tip], style);
    }
}
