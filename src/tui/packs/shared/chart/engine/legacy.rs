//! Classic ratatui chart fallback and charset support check.

use crate::core::pack::glyph::ChartCharset;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use ratatui::widgets::{Axis, Block, Borders, Chart, Dataset};
use ratatui::Frame;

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
