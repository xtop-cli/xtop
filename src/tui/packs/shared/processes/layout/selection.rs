//! Sort-marker column resolution and the visible-row window.

use super::column::Column;
use super::cpu_columns::CpuColumns;

/// Which column carries the sort marker, from the kernel's sort label
/// (`"PID"`, `"Name"`, `"Mem"`, `"CPU%"`). CPU sorts on the raw per-process
/// value, so the core-basis column is marked whenever it exists; in
/// total-only mode the total column is the CPU column.
pub fn sorted_column(sort_label: &str, mode: CpuColumns, show_memory: bool) -> Option<Column> {
    match sort_label {
        "PID" => Some(Column::Pid),
        "Name" => Some(Column::Name),
        "CPU%" => match mode {
            CpuColumns::Core => Some(Column::CpuCore),
            CpuColumns::Total => Some(Column::CpuTotal),
            CpuColumns::Both => Some(Column::CpuCore),
        },
        "Mem" if show_memory => Some(Column::Mem),
        _ => None,
    }
}

/// Window start around the selected index (selection always visible; page
/// jumps keep ~half a screen of context).
pub fn window_start(sel_idx: usize, n: usize, view_h: usize) -> usize {
    if n <= view_h {
        0
    } else {
        (sel_idx.saturating_sub(view_h / 2)).min(n - view_h)
    }
}
