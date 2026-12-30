use super::style::{block_for, style_for};
use ratatui::prelude::*;
use ratatui::widgets::{Gauge, LineGauge, Sparkline};
use xtop_addon_api::widget as c;

pub(crate) fn block(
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

pub(crate) fn gauge(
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

pub(crate) fn bar(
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

pub(crate) fn sparkline(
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
