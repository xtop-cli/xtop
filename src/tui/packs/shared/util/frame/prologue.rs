//! Standard widget frame block and its draw prologue.

use crate::core::pack::glyph::border_for;
use crate::core::pack::WidgetState;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders};
use ratatui::Frame;
use serde_json::Value;

use super::options::resolved_borders;

/// The standard widget frame block: title, all borders, theme colors.
///
/// The border set comes from the contract (`border_for` of the resolved
/// borders choice), never from a pack-private mapping.
fn widget_block(
    state: &dyn WidgetState,
    widget: &str,
    opts: Option<&Value>,
    title: impl Into<Line<'static>>,
    fg: Color,
    bg: Color,
) -> Block<'static> {
    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_set(border_for(resolved_borders(state, widget, opts)))
        .style(Style::default().fg(fg).bg(bg))
}

/// Draw the widget frame and return the area inside it.
///
/// Most render functions share this prologue: build the bordered block,
/// paint it over `area`, and continue drawing inside the returned `inner`
/// rect. The header widget is the exception (its block belongs to a
/// `Paragraph`) and keeps its own construction.
#[allow(clippy::too_many_arguments)]
pub fn draw_frame(
    f: &mut Frame,
    state: &dyn WidgetState,
    widget: &str,
    opts: Option<&Value>,
    title: impl Into<Line<'static>>,
    fg: Color,
    bg: Color,
    area: Rect,
) -> Rect {
    let block = widget_block(state, widget, opts, title, fg, bg);
    let inner = block.inner(area);
    f.render_widget(block, area);
    inner
}
