//! Draw-list replay: turn a guest
//! [`DrawList`](crate::core::addons::contract::widget::DrawList) into ratatui
//! widgets on the frame.
//!
//! Every op rect is relative to the widget area and is clipped here, so a
//! guest can never draw outside its own area.

mod clip;
mod ops;

#[cfg(test)]
mod tests;

use crate::core::addons::contract::widget as c;
use ratatui::prelude::{Frame, Rect};

/// Replay `list` inside `area`.
pub fn replay(f: &mut Frame, area: Rect, list: &c::DrawList) {
    for op in &list.ops {
        match op {
            c::Op::Block {
                rect,
                border,
                title,
                fg,
                bg,
            } => ops::block(
                f,
                clip::clip(area, rect),
                *border,
                title.as_deref(),
                *fg,
                *bg,
            ),
            c::Op::Text {
                rect,
                spans,
                align,
                wrap,
            } => ops::text(f, clip::clip(area, rect), spans, *align, *wrap),
            c::Op::Gauge {
                rect,
                ratio,
                label,
                fg,
                bg,
                border,
            } => ops::gauge(
                f,
                clip::clip(area, rect),
                *ratio,
                label.as_deref(),
                *fg,
                *bg,
                *border,
            ),
            c::Op::Bar {
                rect,
                ratio,
                label,
                fg,
                bg,
                border,
            } => ops::bar(
                f,
                clip::clip(area, rect),
                *ratio,
                label.as_deref(),
                *fg,
                *bg,
                *border,
            ),
            c::Op::Sparkline { rect, data, fg, bg } => {
                ops::sparkline(f, clip::clip(area, rect), data, *fg, *bg);
            }
            c::Op::Chart {
                rect,
                datasets,
                x_bounds,
                y_bounds,
                border,
                fg,
                bg,
                marker,
            } => ops::chart(
                f,
                clip::clip(area, rect),
                datasets,
                *x_bounds,
                *y_bounds,
                *border,
                *fg,
                *bg,
                *marker,
            ),
        }
    }
}
