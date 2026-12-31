//! Device-row formatting and width-tier dispatch.

use crate::tui::packs::shared::util::{format_rate, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::DiskIOInfo;

use crate::tui::packs::disk_io::render::{BAR_WIDTH_MIN, COMPACT_MAX};

use super::compact::device_row_compact;
use super::wide::device_row_wide;

/// One device row (`name R rate W rate` + rate bars on wide rows), clipped
/// to the row width; returns the y below the drawn line.
#[allow(clippy::too_many_arguments)]
pub(crate) fn device_row(
    painter: &mut Painter,
    inner: Rect,
    y: u16,
    d: &DiskIOInfo,
    max_read: f64,
    max_write: f64,
    rx: Color,
    tx: Color,
    dim: Color,
    fg_color: Color,
) -> u16 {
    let compact = inner.width < COMPACT_MAX;
    let spaced = if compact {
        format_rate(d.read_speed).replace(' ', "")
    } else {
        format_rate(d.read_speed)
    };
    let w_text = if compact {
        format_rate(d.write_speed).replace(' ', "")
    } else {
        format_rate(d.write_speed)
    };

    if inner.width >= BAR_WIDTH_MIN {
        return device_row_wide(
            painter, inner, y, d, max_read, max_write, &spaced, &w_text, rx, tx, dim, fg_color,
        );
    }
    device_row_compact(
        painter, inner, y, d, &spaced, &w_text, rx, tx, dim, fg_color,
    )
}
