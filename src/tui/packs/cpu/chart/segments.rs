//! Usage/temp/power token segments of the unified row.

use crate::tui::packs::shared::util::Painter;
use ratatui::prelude::*;

use super::segment::draw_token_segment;

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_segments(
    painter: &mut Painter,
    dim: Color,
    inner: Rect,
    y: u16,
    end: u16,
    avg: f64,
    usage_color: Color,
    temp: Option<(f32, Color, f64)>,
    power: Option<(f64, Color, f64)>,
    chunk: u16,
) {
    let mut x = inner.x;

    // usage segment
    x = draw_token_segment(
        painter,
        dim,
        inner,
        y,
        x,
        end,
        "usage",
        &format!("{avg:.0}%"),
        usage_color,
        avg,
        chunk,
    );
    // temp segment (only when a per-core temperature exists)
    if let Some((t, color, pct)) = temp {
        x = draw_token_segment(
            painter,
            dim,
            inner,
            y,
            x,
            end,
            "temp",
            &format!("{t:.0}°"),
            color,
            pct,
            chunk,
        );
    }
    // power segment (only when the kernel reports a package power)
    if let Some((w, color, pct)) = power {
        draw_token_segment(
            painter,
            dim,
            inner,
            y,
            x,
            end,
            "power",
            &format!("{}W", crate::tui::packs::shared::util::format_watts(w)),
            color,
            pct,
            chunk,
        );
    }
}
