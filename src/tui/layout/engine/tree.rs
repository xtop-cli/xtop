use super::render::render_named;
use crate::core::layout::{Direction, LayoutArea, LayoutConstraint, LayoutNode};
use crate::core::plugins::runtime::PluginWidget;
use crate::core::state::AppState;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::Frame;
use std::collections::HashMap;

pub(super) fn render_node(
    f: &mut Frame,
    state: &mut AppState,
    area: Rect,
    node: &LayoutNode,
    plugin_widgets: &HashMap<String, PluginWidget>,
) {
    match node {
        LayoutNode::Widget { name, options } => {
            render_named(f, state, name, area, plugin_widgets, options.as_ref());
        }
        LayoutNode::Split { direction, areas } => {
            if areas.is_empty() {
                return;
            }
            let constraints: Vec<Constraint> = areas.iter().map(to_ratatui_constraint).collect();
            let chunks = match direction {
                Direction::Horizontal => Layout::horizontal(constraints).split(area),
                Direction::Vertical => Layout::vertical(constraints).split(area),
            };
            for (i, chunk) in chunks.iter().enumerate() {
                if i < areas.len() {
                    render_node(f, state, *chunk, &areas[i].node, plugin_widgets);
                }
            }
        }
    }
}

/// Find the display options of the first widget node named `name` in a
/// layout tree (pre-order, depth first), if any.
///
/// Used by render paths that draw a widget by name without walking the tree
/// themselves (fullscreen and minimal views): the widget instance's options
/// come from the layout it would render under, or `None` when the current
/// layout has no such node (the widget then renders with default behavior).
pub fn widget_node_options<'a>(node: &'a LayoutNode, name: &str) -> Option<&'a serde_json::Value> {
    match node {
        LayoutNode::Widget {
            name: widget_name,
            options,
        } => {
            if widget_name == name {
                options.as_ref()
            } else {
                None
            }
        }
        LayoutNode::Split { areas, .. } => areas
            .iter()
            .find_map(|area| widget_node_options(&area.node, name)),
    }
}

fn to_ratatui_constraint(area: &LayoutArea) -> Constraint {
    match area.constraint {
        LayoutConstraint::Length(n) => Constraint::Length(n),
        LayoutConstraint::Percentage(p) => Constraint::Percentage(p),
        LayoutConstraint::Fill => Constraint::Fill(1),
    }
}
