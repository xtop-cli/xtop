//! Sparkline and chart leaf rendering.

use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::symbols::Marker;
use ratatui::widgets::{Axis, Block, Borders, Chart, Dataset, GraphType, Sparkline, Widget};
use ratatui::Frame;
use xtop_addon_api::widget::Marker as WireMarker;
use xtop_layer_api::scene::{ChartNode, SparklineNode, ThemeColor};
use xtop_layer_api::LayerTheme;

use super::super::super::styles;

type OwnedDataset = (String, Vec<(f64, f64)>, Option<[u8; 3]>);

pub(crate) fn render_sparkline(
    f: &mut Frame,
    area: Rect,
    node: &SparklineNode,
    theme: &LayerTheme,
) {
    let style = styles::scene_style(node.style.as_ref(), theme);
    let accent = styles::color(theme, ThemeColor::Accent);
    let data: Vec<u64> = node
        .data
        .iter()
        .map(|value| {
            if value.is_finite() && *value > 0.0 {
                value.round().min(u64::MAX as f64) as u64
            } else {
                0
            }
        })
        .collect();
    Sparkline::default()
        .data(&data)
        .style(style.fg(accent))
        .render(area, f.buffer_mut());
}

pub(crate) fn render_chart(f: &mut Frame, area: Rect, node: &ChartNode, theme: &LayerTheme) {
    let style = styles::scene_style(node.style.as_ref(), theme);
    let marker = marker(node.marker);
    let owned: Vec<OwnedDataset> = node
        .datasets
        .iter()
        .map(|dataset| {
            let points = dataset
                .points
                .iter()
                .filter(|point| point[0].is_finite() && point[1].is_finite())
                .map(|point| (point[0], point[1]))
                .collect();
            (dataset.name.clone(), points, dataset.color)
        })
        .collect();
    let accent = styles::color(theme, ThemeColor::Accent);
    let datasets: Vec<Dataset> = owned
        .iter()
        .map(|(name, points, color)| {
            let style = match color {
                Some(color) => Style::default().fg(styles::rgb(*color)),
                None => Style::default().fg(accent),
            };
            Dataset::default()
                .name(name.clone())
                .marker(marker)
                .graph_type(GraphType::Line)
                .style(style)
                .data(points.as_slice())
        })
        .collect();
    let x_bounds = node.x_bounds.unwrap_or([0.0, 1.0]);
    let y_bounds = node.y_bounds.unwrap_or([0.0, 1.0]);
    let mut chart = Chart::new(datasets)
        .style(style)
        .x_axis(Axis::default().style(style).bounds(x_bounds))
        .y_axis(Axis::default().style(style).bounds(y_bounds));
    if node.border.is_some() {
        chart = chart.block(
            Block::default()
                .borders(Borders::ALL)
                .border_set(styles::border_set(node.border))
                .border_style(style),
        );
    }
    chart.render(area, f.buffer_mut());
}

fn marker(marker: WireMarker) -> Marker {
    match marker {
        WireMarker::Dot => Marker::Dot,
        WireMarker::Block => Marker::Block,
        WireMarker::HalfBlock => Marker::HalfBlock,
        WireMarker::Bar => Marker::Bar,
        WireMarker::Braille => Marker::Braille,
    }
}
