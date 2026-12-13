//! One-row mini sparks (UX9.4/9.6: per-process cpu sparks, free-share
//! sparks).
//!
//! Unlike the engine's height-1 *sparkline* mode (a compressed continuous
//! band that always uses the block ramp), these sparks map **discrete
//! samples** to **discrete cells** — one braille cell already carries 4
//! vertical sub-levels, so a braille spark is a row of `⣀⣰⣶⣿` glyphs
//! (charset `braille`) and a block spark a row of `▁▂▃▄▅▆▇█` glyphs. Both are
//! colored per cell through the caller's role mapping (heat rules for usage
//! sparks, scarcity rules for free-share sparks).

use crate::core::render::glyph::ChartCharset;

use super::engine::{BLOCK_LEVELS, BLOCK_PER_ROW, BRAILLE_LEVELS, BRAILLE_PER_ROW};

/// Glyph for one spark cell at `level` under `charset`.
pub fn spark_glyph(charset: ChartCharset, level: usize) -> char {
    let max_levels = if charset == ChartCharset::Braille {
        BRAILLE_PER_ROW
    } else {
        BLOCK_PER_ROW
    };
    let level = level.clamp(1, max_levels);
    if charset == ChartCharset::Braille {
        BRAILLE_LEVELS[level]
    } else {
        BLOCK_LEVELS[level]
    }
}

/// The max sub-levels one spark cell can show under `charset`.
pub fn spark_levels(charset: ChartCharset) -> usize {
    if charset == ChartCharset::Braille {
        BRAILLE_PER_ROW
    } else {
        BLOCK_PER_ROW
    }
}

/// Plan a one-row spark of `values` (oldest → newest) into `width` cells.
///
/// Returns one `(glyph, role)` pair per painted cell, left to right. When
/// the series is shorter than `width` every sample owns one cell (the
/// remaining cells stay empty); longer series are compressed by bucket
/// peaks (each cell takes the highest sample mapped into it). Samples at or
/// below zero paint no glyph (an idle series is a quiet line, not a zero
/// column of empty cells — callers place the `·` placeholder themselves).
/// `y_max` is the full-scale value (a level-`spark_levels` glyph).
pub fn spark_cells(
    charset: ChartCharset,
    values: &[f64],
    width: usize,
    y_max: f64,
    role_of: impl Fn(f64) -> usize,
) -> Vec<(char, usize)> {
    if values.is_empty() || width == 0 || y_max <= 0.0 {
        return Vec::new();
    }
    let levels = spark_levels(charset);
    let n = values.len();
    let mut out: Vec<(char, usize)> = Vec::with_capacity(width);
    for c in 0..width {
        let v = if n <= width {
            values.get(c).copied().unwrap_or(0.0)
        } else {
            // Bucket peak over the samples mapped into this cell.
            let jlo = (c * n).div_ceil(width).min(n);
            let jhi = (((c + 1) * n).div_ceil(width)).min(n);
            values[jlo..jhi].iter().copied().fold(0.0_f64, f64::max)
        };
        if !v.is_finite() || v <= 0.0 {
            continue;
        }
        let level = ((v / y_max * levels as f64).round() as usize).clamp(1, levels);
        out.push((spark_glyph(charset, level), role_of(v)));
    }
    out
}
