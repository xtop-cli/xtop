//! Panel node: bordered/titled container around one scene child.

use ratatui::layout::Rect;
use ratatui::widgets::{Block, Borders, Widget};
use ratatui::Frame;
use xtop_layer_api::scene::PanelNode;
use xtop_layer_api::LayerTheme;

use crate::core::state::AppState;

use super::super::styles;
use super::render_node;

pub(super) fn render(
    f: &mut Frame,
    area: Rect,
    node: &PanelNode,
    app: &mut AppState,
    theme: &LayerTheme,
) {
    let style = styles::panel_style(node.style.as_ref(), theme);
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_set(styles::border_set(node.border))
        .border_style(style)
        .style(style);
    if let Some(title) = &node.title {
        let title_style = styles::role(theme, xtop_layer_api::scene::ThemeColor::Accent);
        block = block.title(ratatui::text::Span::styled(
            format!(" {title} "),
            title_style,
        ));
    }
    let inner = block.inner(area);
    block.render(area, f.buffer_mut());
    if inner.width > 0 && inner.height > 0 {
        render_node(f, inner, &node.content, app, theme);
    }
}
