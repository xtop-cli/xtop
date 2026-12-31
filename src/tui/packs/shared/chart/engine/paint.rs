//! Column painting: levels, glyph selection and colored cell writes.

use crate::core::pack::glyph::to_color;
use ratatui::layout::Rect;
use ratatui::style::Style;

use crate::tui::packs::shared::util::{gauge_gradient, Painter};

use super::levels::{BLOCK_LEVELS, BLOCK_PER_ROW, BRAILLE_LEVELS, BRAILLE_PER_ROW};
use super::spec::Spec;

/// Paint the sampled columns from the bottom text row up.
pub(super) fn paint_columns(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    area: Rect,
    spec: &Spec,
    peaks: &[(f64, usize)],
    levels_total: usize,
    block_ramp: bool,
) {
    let height = area.height as usize;
    // Lit sub-rows per column (0..=levels_total).
    let lit: Vec<usize> = peaks
        .iter()
        .map(|&(v, _)| {
            let level = (v / spec.y_max * levels_total as f64).round() as usize;
            level.min(levels_total)
        })
        .collect();

    let glyph_levels: &[char] = if block_ramp || height == 1 {
        &BLOCK_LEVELS
    } else {
        &BRAILLE_LEVELS
    };
    let per_cell = if block_ramp || height == 1 {
        BLOCK_PER_ROW
    } else {
        BRAILLE_PER_ROW
    };

    // Paint from the bottom text row up.
    for (x, &level) in lit.iter().enumerate() {
        if level == 0 {
            continue;
        }
        let (_, si) = peaks[x];
        let color_idx = match spec.series[si].role {
            Some(role) => role,
            None => gauge_gradient(level as f64 / levels_total as f64 * 100.0, spec.alert_at),
        };
        let color = to_color(palette[color_idx]);
        let style = Style::default().fg(color);
        for ry in (0..height).rev() {
            let sub_below = (height - 1 - ry) * per_cell;
            if level <= sub_below {
                continue;
            }
            let cell_level = (level - sub_below).min(per_cell);
            painter.put(
                area.x + x as u16,
                area.y + ry as u16,
                glyph_levels[cell_level],
                style,
            );
        }
    }
}
