//! Gauge and bar leaf rendering.

use ratatui::layout::Rect;
use ratatui::text::Span;
use ratatui::widgets::{Block, Borders, Gauge, Widget};
use ratatui::Frame;
use xtop_layer_api::scene::{BarNode, GaugeNode, ThemeColor};
use xtop_layer_api::LayerTheme;

use super::super::super::styles;

pub(crate) fn render_gauge(f: &mut Frame, area: Rect, node: &GaugeNode, theme: &LayerTheme) {
    let style = styles::scene_style(node.style.as_ref(), theme);
    let accent = styles::color(theme, ThemeColor::Accent);
    let ratio = if node.ratio.is_finite() {
        node.ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut gauge = Gauge::default()
        .ratio(ratio)
        .gauge_style(style.fg(accent))
        .style(style);
    if let Some(label) = &node.label {
        gauge = gauge.label(Span::styled(label.clone(), style));
    }
    if node.border.is_some() {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_set(styles::border_set(node.border))
            .border_style(style);
        gauge = gauge.block(block);
    }
    gauge.render(area, f.buffer_mut());
}

pub(crate) fn render_bar(f: &mut Frame, area: Rect, node: &BarNode, theme: &LayerTheme) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let style = styles::scene_style(node.style.as_ref(), theme);
    let accent = styles::color(theme, ThemeColor::Accent);
    let dim = styles::color(theme, ThemeColor::Dim);
    let width = area.width as usize;
    let ratio = if node.ratio.is_finite() {
        node.ratio.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let label = node.label.clone().unwrap_or_default();
    let filled = ((width as f64) * ratio).round() as usize;
    let mut chars: Vec<char> = label.chars().take(width).collect();
    while chars.len() < filled.min(width) {
        chars.push('█');
    }
    while chars.len() < width {
        chars.push('░');
    }
    f.buffer_mut().set_string(
        area.x,
        area.y,
        chars.into_iter().collect::<String>(),
        style.fg(accent),
    );
    if area.height > 1 {
        f.buffer_mut()
            .set_string(area.x, area.y + 1, "░".repeat(width), style.fg(dim));
    }
}
