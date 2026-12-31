//! Declarative layer scene rendering.

mod draw;
mod leaf;
mod panel;
mod process;
mod process_format;
mod split;
mod table;
mod table_util;
mod text;
mod widget;

use ratatui::layout::Rect;
use ratatui::Frame;
use xtop_layer_api::scene::{Scene, SceneNode};
use xtop_layer_api::LayerTheme;

use crate::core::state::AppState;

use super::styles;

/// Render a layer scene into `area`, filling the theme background first.
pub(crate) fn render_scene(
    f: &mut Frame,
    area: Rect,
    scene: &Scene,
    app: &mut AppState,
    theme: &LayerTheme,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    f.buffer_mut().set_style(area, styles::base(theme));
    render_node(f, area, &scene.root, app, theme);
}

pub(super) fn render_node(
    f: &mut Frame,
    area: Rect,
    node: &SceneNode,
    app: &mut AppState,
    theme: &LayerTheme,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    match node {
        SceneNode::Split(split) => split::render(f, area, split, app, theme),
        SceneNode::Panel(panel) => panel::render(f, area, panel, app, theme),
        SceneNode::Text(text) => text::render(f, area, text, theme),
        SceneNode::Gauge(gauge) => leaf::render_gauge(f, area, gauge, theme),
        SceneNode::Bar(bar) => leaf::render_bar(f, area, bar, theme),
        SceneNode::Sparkline(spark) => leaf::render_sparkline(f, area, spark, theme),
        SceneNode::Chart(chart) => leaf::render_chart(f, area, chart, theme),
        SceneNode::Table(table) => table::render(f, area, table, theme),
        SceneNode::ProcessTable(table) => process::render(f, area, table, app, theme),
        SceneNode::Widget(widget) => widget::render(f, area, widget, app),
        SceneNode::Draw(draw) => draw::render(f, area, draw),
    }
}
