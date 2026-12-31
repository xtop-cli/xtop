//! Engine entry point: glyph selection, sampling and column painting.

use crate::core::pack::glyph::ChartCharset;
use ratatui::layout::Rect;

use crate::tui::packs::shared::util::Painter;

use super::levels::{BLOCK_PER_ROW, BRAILLE_PER_ROW};
use super::paint::paint_columns;
use super::sample::column_peaks;
use super::spec::Spec;

/// Draw a chart into `area` (already inside the widget frame). Only the
/// engine glyph families are handled; returns `false` for `Dot`/`Bar` so the
/// caller can fall back to the classic ratatui chart.
///
/// `area.height == 1` renders the block-ramp sparkline variant; the engine
/// never paints outside `area`.
pub fn draw(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    area: Rect,
    charset: ChartCharset,
    spec: &Spec,
) -> bool {
    let (per_row, block_ramp) = match charset {
        ChartCharset::Braille => (BRAILLE_PER_ROW, false),
        ChartCharset::Block | ChartCharset::HalfBlock => (BLOCK_PER_ROW, true),
        ChartCharset::Dot | ChartCharset::Bar => return false,
    };
    if area.width < 2 || area.height == 0 || spec.y_max <= 0.0 {
        // A 1-column plot cannot interpolate columns (`width - 1` divisors
        // would be zero); no widget hands one in, and drawing nothing is the
        // safe answer.
        return true;
    }
    let width = area.width as usize;
    let height = area.height as usize;
    // Sparkline mode: one text row cannot host more than 4 braille levels,
    // so height-1 plots always use the 8-level block ramp.
    let levels_total = if height == 1 && !block_ramp {
        BLOCK_PER_ROW
    } else {
        height * per_row
    };
    let peaks = column_peaks(width, spec.series);
    paint_columns(
        painter,
        palette,
        area,
        spec,
        &peaks,
        levels_total,
        block_ramp,
    );
    true
}
