//! Frequency, per-core heat mark and temperature cells.

use crate::core::pack::glyph::ChartCharset;
use crate::tui::packs::shared::chart::{spark_glyph, spark_levels};
use crate::tui::packs::shared::util::{temp_color, Painter, TEMP_HOT_C};
use ratatui::prelude::*;
use xtop_addon_api::model::CpuInfo;

use crate::tui::packs::cpu::options::{FREQ_WIDTH, TEMP_WIDTH};

/// Frequency cell (right-aligned, dim) when enabled and reported.
pub(super) fn paint_freq(
    painter: &mut Painter,
    cpu: &CpuInfo,
    x0: u16,
    prefix_w: u16,
    y: u16,
    dim: Color,
) {
    if cpu.frequency > 0 {
        let freq = format!("{:.2}GHz", cpu.frequency as f64 / 1000.0);
        let x_freq = x0 + prefix_w + 1 + FREQ_WIDTH.saturating_sub(freq.len() as u16);
        painter.text(x_freq, y, &freq, Style::default().fg(dim));
    }
}

/// Per-core heat mark (UX9.5) and temperature cell when the core reports a
/// temperature.
pub(super) fn paint_temp(
    painter: &mut Painter,
    palette: &[[u8; 3]; 16],
    cpu: &CpuInfo,
    charset: ChartCharset,
    col_end: u16,
    y: u16,
) {
    // Per-core heat mark (UX9.5): one braille cell whose height is
    // the temperature's share of the hot anchor, colored by the
    // heat ramp — the braille/block glyph follows the resolved
    // charset. Never fabricated: only when this core reports a
    // temperature.
    if let Some(t) = cpu.temp_c {
        let pct = (t / TEMP_HOT_C * 100.0).clamp(0.0, 100.0);
        let levels = spark_levels(charset);
        let level = ((pct as f64) / 100.0 * levels as f64).round() as usize;
        let glyph = spark_glyph(charset, level.max(1));
        painter.put(
            col_end - TEMP_WIDTH - 1,
            y,
            glyph,
            Style::default().fg(temp_color(palette, t)),
        );
    }
    // Temperature cell (right-aligned in TEMP_WIDTH, ramp colored).
    if let Some(t) = cpu.temp_c {
        let temp = format!("{t:.0}°");
        let x_temp = col_end - TEMP_WIDTH;
        painter.text(
            x_temp + TEMP_WIDTH.saturating_sub(temp.len() as u16),
            y,
            &temp,
            Style::default()
                .fg(temp_color(palette, t))
                .add_modifier(Modifier::BOLD),
        );
    }
}
