//! Classic average usage row when no temp/power data exists.

use crate::tui::packs::shared::util::{block_bar, Painter};
use ratatui::prelude::*;

/// Classic average bar: `Avg: NN%` plus the gauge bar, with no fabricated
/// multi-segment gauge.
pub(super) fn classic_usage_row(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    avg: f64,
    usage_color: Color,
) {
    let label = format!("Avg: {avg:.0}%");
    painter.text(
        inner.x,
        y,
        &label,
        Style::default()
            .fg(usage_color)
            .add_modifier(Modifier::BOLD),
    );
    let bar_x = inner.x + label.len() as u16 + 1;
    let bar_w = (inner.x + inner.width).saturating_sub(bar_x);
    if bar_w > 0 && avg > 0.0 {
        block_bar(
            painter,
            bar_x,
            y,
            bar_w,
            avg,
            Style::default().fg(usage_color),
        );
    }
}
