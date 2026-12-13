//! The per-cell chart engine and the classic ratatui fallback helper.

use crate::core::render::glyph::{to_color, ChartCharset};
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use ratatui::widgets::{Axis, Block, Borders, Chart, Dataset};
use ratatui::Frame;

use crate::tui::packs::shared::util::{gauge_gradient, Painter};

/// Braille glyphs for 0..=4 lit sub-rows within one text row (bottom-up):
/// `⣀` = bottom dot row, `⣰` = bottom half, `⣶` = three quarters, `⣿` = full.
pub(super) const BRAILLE_LEVELS: [char; 5] = [' ', '⣀', '⣰', '⣶', '⣿'];

/// Block glyphs for 0..=8 lit sub-rows (eighths of a text row, bottom-up).
pub(super) const BLOCK_LEVELS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

/// Sub-rows per text row for each glyph family.
pub(super) const BRAILLE_PER_ROW: usize = 4;
pub(super) const BLOCK_PER_ROW: usize = 8;

/// One history line: `values` in ascending `x`, `role = Some(slot)` for a
/// fixed series color (used as-is), `None` for the heat ramp.
#[derive(Debug, Clone, Copy)]
pub struct Series<'a> {
    pub values: &'a [(f64, f64)],
    pub role: Option<usize>,
}

/// What to plot.
#[derive(Debug, Clone, Copy)]
pub struct Spec<'a> {
    pub series: &'a [Series<'a>],
    /// Y-axis ceiling; values at/above it clip at the top row.
    pub y_max: f64,
    /// Heat threshold in % of the axis (feeds `gauge_gradient`).
    pub alert_at: f64,
}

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
    let y_max = spec.y_max;
    // Sparkline mode: one text row cannot host more than 4 braille levels,
    // so height-1 plots always use the 8-level block ramp.
    let levels_total = if height == 1 && !block_ramp {
        BLOCK_PER_ROW
    } else {
        height * per_row
    };

    // Resolve every series onto the columns. Each column samples the
    // piecewise-linear interpolant at its center index, and every sample
    // mapped into the column contributes its maximum too (peak preserving
    // when several samples share one column). The interpolation is what
    // turns a 30-point history into a continuous band instead of dotted
    // braille.
    let mut peaks: Vec<(f64, usize)> = vec![(0.0, 0); width];
    for (si, series) in spec.series.iter().enumerate() {
        let vals = &series.values;
        let n = vals.len();
        if n < 2 {
            continue;
        }
        let scale = n - 1;
        let denom = width - 1;
        for (c, peak) in peaks.iter_mut().enumerate() {
            let center = c as f64 * scale as f64 / denom as f64;
            let mut v = interpolate(vals, center);
            // Samples mapped into this column: j with
            // floor(j * (W-1) / (n-1)) == c, i.e.
            // ceil(c*(n-1)/(W-1)) <= j < ceil((c+1)*(n-1)/(W-1)).
            let jlo = (c * scale).div_ceil(denom);
            let jhi = ((c + 1) * scale).div_ceil(denom).min(n);
            for &(_, y) in &vals[jlo.min(n - 1)..jhi] {
                if y.is_finite() && y > v {
                    v = y;
                }
            }
            if v.is_finite() && v > peak.0 {
                *peak = (v, si);
            }
        }
    }

    // Lit sub-rows per column (0..=levels_total).
    let lit: Vec<usize> = peaks
        .iter()
        .map(|&(v, _)| {
            let level = (v / y_max * levels_total as f64).round() as usize;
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
    true
}

/// Piecewise-linear value at sample index `pos` (samples are x-ordered).
fn interpolate(vals: &[(f64, f64)], pos: f64) -> f64 {
    let n = vals.len();
    let base = (pos.floor() as usize).min(n - 1);
    let frac = pos - base as f64;
    let next = (base + 1).min(n - 1);
    let y0 = vals[base].1;
    let y1 = vals[next].1;
    if !y0.is_finite() {
        return y1;
    }
    if !y1.is_finite() {
        return y0;
    }
    y0 + (y1 - y0) * frac
}

/// True when the engine renders the charset (vs. the classic ratatui path).
pub fn engine_charset(charset: ChartCharset) -> bool {
    matches!(
        charset,
        ChartCharset::Braille | ChartCharset::Block | ChartCharset::HalfBlock
    )
}

/// Classic ratatui chart used by the `dot`/`bar` charsets (the datasets
/// carry the widget's marker, role colors and data; `marker_for` stays
/// meaningful there). The caller owns the axis labels because they differ
/// per widget (percent gauges vs. peak-scaled histories).
#[allow(clippy::too_many_arguments)]
pub fn legacy_chart<'a>(
    f: &mut Frame,
    area: Rect,
    datasets: Vec<Dataset<'a>>,
    x_bounds: [f64; 2],
    y_bounds: [f64; 2],
    y_labels: Vec<String>,
    border_color: Color,
) {
    let chart = Chart::new(datasets)
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(border_color)),
        )
        .x_axis(Axis::default().bounds(x_bounds).labels(vec![Span::raw("")]))
        .y_axis(
            Axis::default()
                .bounds(y_bounds)
                .labels(y_labels.into_iter().map(Span::raw)),
        );
    f.render_widget(chart, area);
}
