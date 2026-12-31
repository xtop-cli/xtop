//! Per-widget chart charset and border option resolution.

use crate::core::pack::glyph::{ChartCharset, WidgetBorders};
use crate::core::pack::WidgetState;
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
