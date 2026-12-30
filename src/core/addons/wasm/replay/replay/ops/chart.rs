use super::style::block_for;
use crate::core::pack::glyph::{marker_for, to_color};
use crate::core::pack::ChartCharset;
use ratatui::prelude::*;
use ratatui::widgets::{Axis, Chart, Dataset, GraphType};
use xtop_addon_api::widget as c;

#[allow(clippy::too_many_arguments)]
pub(crate) fn chart(
    f: &mut Frame,
    area: Rect,
    datasets: &[c::Dataset],
    x_bounds: Option<[f64; 2]>,
    y_bounds: Option<[f64; 2]>,
    border: Option<c::Border>,
    fg: Option<c::Color>,
    bg: Option<c::Color>,
    marker: c::Marker,
) {
    // The datasets borrow from `series`, so build both before the chart and
    // render within this scope.
    let series: Vec<Vec<(f64, f64)>> = datasets
        .iter()
        .map(|d| d.points.iter().map(|p| (p[0], p[1])).collect())
        .collect();
    let marker = marker_for(charset_for(marker));
    let datasets: Vec<Dataset> = datasets
        .iter()
        .zip(series.iter())
        .map(|(d, points)| {
            let mut dataset = Dataset::default()
                .data(points)
                .marker(marker)
                .graph_type(GraphType::Line);
            if !d.name.is_empty() {
                dataset = dataset.name(d.name.clone());
            }
            if let Some(color) = d.color {
                dataset = dataset.style(Style::default().fg(to_color(color)));
            }
            dataset
        })
        .collect();

    let mut chart = Chart::new(datasets);
    if let Some(bounds) = x_bounds {
        chart = chart.x_axis(Axis::default().bounds(bounds));
    }
    if let Some(bounds) = y_bounds {
        chart = chart.y_axis(Axis::default().bounds(bounds));
    }
    if let Some(border) = border {
        chart = chart.block(block_for(border, None, fg, bg));
    }
    f.render_widget(chart, area);
}

fn charset_for(marker: c::Marker) -> ChartCharset {
    match marker {
        c::Marker::Braille => ChartCharset::Braille,
        c::Marker::Dot => ChartCharset::Dot,
        c::Marker::Block => ChartCharset::Block,
        c::Marker::HalfBlock => ChartCharset::HalfBlock,
        c::Marker::Bar => ChartCharset::Bar,
    }
}
