//! Split layout node: space allocation and recursive rendering.

mod alloc;

use ratatui::layout::Rect;
use ratatui::Frame;
use xtop_layer_api::scene::{SplitDirection, SplitNode};
use xtop_layer_api::LayerTheme;

use crate::core::state::AppState;

use super::render_node;
pub(crate) use alloc::allocate;

pub(super) fn render(
    f: &mut Frame,
    area: Rect,
    node: &SplitNode,
    app: &mut AppState,
    theme: &LayerTheme,
) {
    let total = match node.direction {
        SplitDirection::Horizontal => area.width,
        SplitDirection::Vertical => area.height,
    };
    let lengths = allocate(&node.children, total);
    let mut offset = 0u16;
    for (child, length) in node.children.iter().zip(lengths) {
        let length = length.min(total.saturating_sub(offset));
        if length == 0 {
            continue;
        }
        let rect = match node.direction {
            SplitDirection::Horizontal => Rect {
                x: area.x + offset,
                y: area.y,
                width: length,
                height: area.height,
            },
            SplitDirection::Vertical => Rect {
                x: area.x,
                y: area.y + offset,
                width: area.width,
                height: length,
            },
        };
        render_node(f, rect, &child.node, app, theme);
        offset = offset.saturating_add(length);
        if offset >= total {
            break;
        }
    }
}

#[cfg(test)]
mod tests;
