//! Process table node: split across cells, sorting and rendering.

mod cells;
mod sort;
mod spec;

use std::collections::HashSet;

use ratatui::layout::Rect;
use ratatui::widgets::{Block, Borders, Widget};
use ratatui::Frame;
use xtop_addon_api::model::ProcessInfo;
use xtop_layer_api::scene::{
    ProcessColumn, ProcessTableNode, TableCell, TableColumn, TableRow, ThemeColor,
};
use xtop_layer_api::LayerTheme;

use crate::core::state::AppState;

use super::super::styles;
use super::table::render_rows;
use cells::cell;
use spec::spec;

pub(super) fn render(
    f: &mut Frame,
    area: Rect,
    node: &ProcessTableNode,
    app: &mut AppState,
    theme: &LayerTheme,
) {
    let columns = if node.columns.is_empty() {
        vec![
            ProcessColumn::Pid,
            ProcessColumn::Name,
            ProcessColumn::Cpu,
            ProcessColumn::Memory,
            ProcessColumn::Command,
        ]
    } else {
        node.columns.clone()
    };
    let pids: Option<HashSet<u32>> = node
        .pids
        .as_ref()
        .map(|list| list.iter().copied().collect());
    let mut rows_refs: Vec<&ProcessInfo> = app
        .snapshot_cache()
        .map(|snapshot| {
            snapshot
                .processes
                .iter()
                .filter(|process| pids.as_ref().is_none_or(|set| set.contains(&process.pid)))
                .collect()
        })
        .unwrap_or_default();
    if let Some(sort) = &node.sort {
        sort::sort_processes(&mut rows_refs, &sort.column, sort.descending);
    }
    if let Some(limit) = node.limit {
        rows_refs.truncate(limit);
    }
    let selected = node
        .selected_pid
        .and_then(|pid| rows_refs.iter().position(|process| process.pid == pid));
    let specs: Vec<TableColumn> = columns.iter().map(|column| spec(*column)).collect();
    let rows: Vec<TableRow> = rows_refs
        .iter()
        .map(|process| TableRow {
            cells: columns
                .iter()
                .map(|column| TableCell {
                    text: cell(app, process, *column),
                    style: None,
                })
                .collect(),
        })
        .collect();
    let inner = render_title_block(f, area, node.title.as_deref(), theme);
    render_rows(f, inner, &specs, &rows, selected, None, theme);
}

fn render_title_block(f: &mut Frame, area: Rect, title: Option<&str>, theme: &LayerTheme) -> Rect {
    let Some(title) = title else {
        return area;
    };
    let style = styles::scene_style(None, theme);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(styles::border_set(None))
        .border_style(style)
        .title(ratatui::text::Span::styled(
            format!(" {title} "),
            styles::role(theme, ThemeColor::Accent),
        ));
    let inner = block.inner(area);
    block.render(area, f.buffer_mut());
    inner
}
