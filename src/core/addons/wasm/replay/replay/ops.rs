//! Per-op rendering helpers for [`super::replay`].

use crate::core::addons::contract::widget as c;
use crate::core::render::glyph::{border_for, marker_for, to_color};
use crate::core::render::{ChartCharset, WidgetBorders};
use ratatui::prelude::*;
use ratatui::widgets::{
    Axis, Block, Borders, Chart, Dataset, Gauge, GraphType, LineGauge, Paragraph, Sparkline, Wrap,
};

pub(super) fn block(
    f: &mut Frame,
    area: Rect,
    border: c::Border,
    title: Option<&str>,
    fg: Option<c::Color>,
    bg: Option<c::Color>,
) {
    let block = block_for(border, title, fg, bg);
    f.render_widget(block, area);
}

pub(super) fn text(f: &mut Frame, area: Rect, spans: &[c::Span], align: c::Align, wrap: bool) {
    if spans.is_empty() {
        return;
    }
    let mut paragraph = Paragraph::new(spans_to_text(spans)).alignment(alignment_for(align));
    if wrap {
        paragraph = paragraph.wrap(Wrap { trim: false });
    }
    f.render_widget(paragraph, area);
}

pub(super) fn gauge(
    f: &mut Frame,
    area: Rect,
    ratio: f64,
    label: Option<&str>,
    fg: Option<c::Color>,
    bg: Option<c::Color>,
    border: Option<c::Border>,
) {
    let mut gauge = Gauge::default()
        .ratio(ratio.clamp(0.0, 1.0))
        .gauge_style(style_for(fg, bg));
    if let Some(label) = label {
        gauge = gauge.label(label.to_string());
    }
    if let Some(border) = border {
        gauge = gauge.block(block_for(border, None, None, None));
    }
    f.render_widget(gauge, area);
}

pub(super) fn bar(
    f: &mut Frame,
    area: Rect,
    ratio: f64,
    label: Option<&str>,
    fg: Option<c::Color>,
    bg: Option<c::Color>,
    border: Option<c::Border>,
) {
    let mut bar = LineGauge::default()
        .ratio(ratio.clamp(0.0, 1.0))
        .filled_style(style_for(fg, bg));
    if let Some(label) = label {
        bar = bar.label(label.to_string());
    }
    if let Some(border) = border {
        bar = bar.block(block_for(border, None, None, None));
    }
    f.render_widget(bar, area);
}

pub(super) fn sparkline(
    f: &mut Frame,
    area: Rect,
    data: &[f64],
    fg: Option<c::Color>,
    bg: Option<c::Color>,
) {
    let data: Vec<u64> = data
        .iter()
        .map(|v| if *v > 0.0 { v.round() as u64 } else { 0 })
        .collect();
    let sparkline = Sparkline::default().data(data).style(style_for(fg, bg));
    f.render_widget(sparkline, area);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn chart(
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

fn style_for(fg: Option<c::Color>, bg: Option<c::Color>) -> Style {
    let mut style = Style::default();
    if let Some(color) = fg {
        style = style.fg(to_color(color));
    }
    if let Some(color) = bg {
        style = style.bg(to_color(color));
    }
    style
}

fn block_for(
    border: c::Border,
    title: Option<&str>,
    fg: Option<c::Color>,
    bg: Option<c::Color>,
) -> Block<'static> {
    let borders = match border {
        c::Border::Native => WidgetBorders::Native,
        c::Border::Rounded => WidgetBorders::Rounded,
        c::Border::Double => WidgetBorders::Double,
        c::Border::Plain => WidgetBorders::Plain,
        c::Border::Ascii => WidgetBorders::Ascii,
    };
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_set(border_for(borders))
        .style(style_for(fg, bg));
    if let Some(title) = title {
        block = block.title(title.to_string());
    }
    block
}

fn to_span(span: &c::Span) -> Span<'static> {
    let mut style = style_for(span.fg, span.bg);
    if span.bold {
        style = style.bold();
    }
    if span.italic {
        style = style.italic();
    }
    if span.underlined {
        style = style.underlined();
    }
    if span.dim {
        style = style.dim();
    }
    Span::styled(span.text.clone(), style)
}

/// Flatten contract spans into a ratatui [`Text`], splitting on `\n` so a
/// guest can draw a multi-line block with a single text op.
fn spans_to_text(spans: &[c::Span]) -> Text<'static> {
    let mut lines: Vec<Line<'static>> = vec![Line::default()];
    for span in spans {
        let mut parts = span.text.split('\n').peekable();
        while let Some(part) = parts.next() {
            if !part.is_empty() {
                let mut styled = to_span(span);
                styled.content = part.to_string().into();
                if let Some(line) = lines.last_mut() {
                    line.spans.push(styled);
                }
            }
            if parts.peek().is_some() {
                lines.push(Line::default());
            }
        }
    }
    Text::from(lines)
}

fn alignment_for(align: c::Align) -> Alignment {
    match align {
        c::Align::Left => Alignment::Left,
        c::Align::Center => Alignment::Center,
        c::Align::Right => Alignment::Right,
    }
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
