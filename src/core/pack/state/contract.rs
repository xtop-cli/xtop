use std::collections::VecDeque;

use crate::core::pack::glyph::{ChartCharset, WidgetBorders};
use crate::core::plugins::runtime::AlertThresholds;
use xtop_addon_api::model::{ProcessInfo, SystemInfo, SystemSnapshot};

use super::history::widget_state_history;
use super::mapping::widget_state_mapping;
use super::options::widget_state_options;
use super::theme::widget_state_theme;
use super::view::widget_state_view;

/// The minimum a widget renderer needs to know about the running app, sampled
/// per tick. Read-only by design: widgets never mutate app state.
pub trait WidgetState {
    /// The current system sample (one per tick). `None` before the first tick.
    fn snapshot(&self) -> Option<&SystemSnapshot>;

    widget_state_theme!();
    widget_state_history!();
    widget_state_view!();
    widget_state_mapping!();
    widget_state_options!();
}
