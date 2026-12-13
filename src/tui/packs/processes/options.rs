//! Process-table options and laid-out segments.

use crate::tui::packs::shared::processes::{layout_columns, Column, CpuColumns};
use serde_json::Value;

pub(crate) use crate::tui::packs::shared::processes::{
    column_toggles, sorted_column, window_start,
};
pub(crate) use crate::tui::packs::shared::util::format_total_cpu;

/// One laid-out column segment: `x` is the first cell, `width` the cell
/// width; a separator follows every segment except the last.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Segment {
    pub col: Column,
    pub x: u16,
    pub width: u16,
}

/// Lay the shared column selection out left to right starting at `x0`.
pub(crate) fn layout_segments(
    mode: CpuColumns,
    show_memory: bool,
    show_user: bool,
    show_cmd: bool,
    x0: u16,
    inner_width: u16,
) -> (Vec<Segment>, u16) {
    let (widths, spark_w) = layout_columns(mode, show_memory, show_user, show_cmd, inner_width);
    let mut x = x0;
    let mut segments = Vec::with_capacity(widths.len());
    for (col, width) in widths {
        segments.push(Segment { col, x, width });
        x += width + 1; // separator column
    }
    (segments, spark_w)
}

/// The `zebra` option (default on).
pub(crate) fn zebra(opts: Option<&Value>) -> bool {
    opts.and_then(|o| o.get("zebra").and_then(Value::as_bool))
        .unwrap_or(true)
}

/// The `tree` option (default off).
pub(crate) fn tree(opts: Option<&Value>) -> bool {
    opts.and_then(|o| o.get("tree").and_then(Value::as_bool))
        .unwrap_or(false)
}
