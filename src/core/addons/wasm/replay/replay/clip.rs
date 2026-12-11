//! Clipping of relative contract rects into the widget area.

use crate::core::addons::contract::widget as c;
use ratatui::prelude::Rect;

/// Convert a relative contract rect into an absolute, clipped frame rect.
pub(super) fn clip(area: Rect, r: &c::Rect) -> Rect {
    let x = area.x.saturating_add(r.x).min(area.right());
    let y = area.y.saturating_add(r.y).min(area.bottom());
    let width = r.width.min(area.right().saturating_sub(x));
    let height = r.height.min(area.bottom().saturating_sub(y));
    Rect {
        x,
        y,
        width,
        height,
    }
}
