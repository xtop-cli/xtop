//! Process-table layout and viewport planning.

use crate::core::pack::WidgetState;
use crate::tui::packs::shared::processes::{Column, CpuColumns};
use ratatui::prelude::*;
use serde_json::Value;
use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::options::{
    column_toggles, layout_segments, sorted_column, window_start, zebra, Segment,
};
use crate::tui::packs::processes::tree::TreeEntry;

pub(super) struct TablePlan {
    pub mode: CpuColumns,
    pub zebra: bool,
    pub cores: usize,
    pub query: String,
    pub sorted_col: Option<Column>,
    pub direction: &'static str,
    pub n: usize,
    pub view_h: u16,
    pub windowed: bool,
    pub content_w: u16,
    pub segments: Vec<Segment>,
    pub spark_w: u16,
    pub selected: Option<u32>,
    pub start: usize,
}

pub(super) fn plan_table(
    state: &dyn WidgetState,
    opts: Option<&Value>,
    inner: Rect,
    items: &[&ProcessInfo],
    entries: &[TreeEntry],
) -> Option<TablePlan> {
    let mode = match opts {
        None => CpuColumns::Core,
        Some(o) => CpuColumns::from_options(o),
    };
    let (show_memory, show_user, show_cmd) = column_toggles(opts);
    let zebra = zebra(opts);
    let cores = state.logical_core_count().max(1);
    let query = state.search_query().to_owned();
    let desc = state.process_sort_desc();
    let sorted_col = sorted_column(state.process_sort_label(), mode, show_memory);
    let direction = if desc { "▼" } else { "▲" };

    let n = entries.len();
    let view_h = inner.height - 1; // header row
    let windowed = n > view_h as usize;
    // A 1-column dim scrollbar at the right edge when the list is windowed.
    let content_w = if windowed {
        inner.width - 1
    } else {
        inner.width
    };

    let (segments, spark_w) =
        layout_segments(mode, show_memory, show_user, show_cmd, inner.x, content_w);
    if segments.is_empty() {
        return None;
    }

    // Window start around the selected index (selection always visible).
    let selected = state.process_selected_pid();
    let sel_idx = selected
        .and_then(|pid| {
            entries
                .iter()
                .position(|entry| items[entry.index].pid == pid)
        })
        .unwrap_or(0);
    let start = window_start(sel_idx, n, view_h as usize);
    Some(TablePlan {
        mode,
        zebra,
        cores,
        query,
        sorted_col,
        direction,
        n,
        view_h,
        windowed,
        content_w,
        segments,
        spark_w,
        selected,
        start,
    })
}
