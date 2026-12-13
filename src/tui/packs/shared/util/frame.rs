//! Widget frame prologue, glyph option resolution and chart x bounds.

use crate::core::render::glyph::{border_for, ChartCharset, WidgetBorders};
use crate::core::render::WidgetState;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders};
use ratatui::Frame;
use serde_json::Value;

/// The option key that overrides the per-widget chart charset.
pub const OPT_CHARSET: &str = "charset";
/// The option key that overrides the per-widget border set.
pub const OPT_BORDERS: &str = "borders";

fn charset_from_value(value: &Value) -> Option<ChartCharset> {
    match value.as_str() {
        Some("braille") => Some(ChartCharset::Braille),
        Some("dot") => Some(ChartCharset::Dot),
        Some("block") => Some(ChartCharset::Block),
        Some("half_block") => Some(ChartCharset::HalfBlock),
        Some("bar") => Some(ChartCharset::Bar),
        _ => None,
    }
}

fn borders_from_value(value: &Value) -> Option<WidgetBorders> {
    match value.as_str() {
        Some("native") => Some(WidgetBorders::Native),
        Some("rounded") => Some(WidgetBorders::Rounded),
        Some("double") => Some(WidgetBorders::Double),
        Some("plain") => Some(WidgetBorders::Plain),
        Some("ascii") => Some(WidgetBorders::Ascii),
        _ => None,
    }
}

/// The effective chart charset for a widget instance:
/// layout-node `options.charset` (contract enum serde name, e.g.
/// `"half_block"`) wins; otherwise the style-config value
/// (`state.charset(widget)`) — the contract default when the config sets
/// nothing either.
pub fn resolved_charset(
    state: &dyn WidgetState,
    widget: &str,
    opts: Option<&Value>,
) -> ChartCharset {
    opts.and_then(|o| o.get(OPT_CHARSET))
        .and_then(charset_from_value)
        .unwrap_or_else(|| state.charset(widget))
}

/// The effective border set for a widget instance: the layout-node
/// `options.borders` key (serde name, e.g. `"rounded"`) wins; otherwise the
/// style-config value (`state.borders(widget)`), whose default is `Native`.
pub fn resolved_borders(
    state: &dyn WidgetState,
    widget: &str,
    opts: Option<&Value>,
) -> WidgetBorders {
    opts.and_then(|o| o.get(OPT_BORDERS))
        .and_then(borders_from_value)
        .unwrap_or_else(|| state.borders(widget))
}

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

/// X-axis bounds for a history chart: from the first to the last sample,
/// widened to at least one unit so ratatui never sees an empty span.
pub fn x_bounds(data: &[(f64, f64)]) -> [f64; 2] {
    match (data.first(), data.last()) {
        (Some(&(x0, _)), Some(&(x1, _))) if x1 > x0 => [x0, x1],
        (Some(&(x, _)), _) => [x, x + 1.0],
        _ => [0.0, 100.0],
    }
}
