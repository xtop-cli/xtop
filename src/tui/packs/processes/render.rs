//! Processes widget entry point, viewport and table composition.

use crate::core::render::glyph::to_color;
use crate::core::render::WidgetState;
use crate::tui::packs::shared::processes::{Column, CpuColumns, CPU_W, PID_W};
use crate::tui::packs::shared::util::{
    draw_frame, resolved_charset, Painter, ROLE_ACCENT, ROLE_BG, ROLE_DIM,
};
use ratatui::prelude::*;
use ratatui::Frame;

use crate::tui::packs::processes::options::{
    column_toggles, layout_segments, sorted_column, tree, window_start, zebra,
};
use crate::tui::packs::processes::paint::paint_cell;
use crate::tui::packs::processes::tree::tree_entries;

pub fn render(f: &mut Frame, state: &dyn WidgetState, area: Rect) {
    let opts = state.widget_options();
    let fg = to_color(*state.theme_fg());
    let bg = to_color(*state.theme_bg());
    let palette = state.theme_palette();
    let dim_bg = to_color(palette[ROLE_DIM]);
    let accent = to_color(palette[ROLE_ACCENT]);
    let charset = resolved_charset(state, "processes", opts);

    let title = if !state.search_query().is_empty() {
        format!("Processes (filter: {})", state.search_query())
    } else {
        let direction = if state.process_sort_desc() {
            "▼"
        } else {
            "▲"
        };
        format!(
            "Processes (sort: {} {})",
            state.process_sort_label(),
            direction
        )
    };

    let inner = draw_frame(f, state, "processes", opts, title, fg, bg, area);
    if inner.width < PID_W + 1 + CPU_W || inner.height == 0 {
        return;
    }
    let items = state.process_view();
    let entries = tree_entries(&items, tree(opts));

    // --- layout: header row + viewport -------------------------------------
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
        return;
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

    let dim = to_color(palette[ROLE_DIM]);
    let mut painter = Painter::new(f.buffer_mut());

    // --- header row (accent, bold; sort marker only in the sorted cell) -----
    for seg in &segments {
        let label = seg.col.label(mode);
        // The spark column header only fits its wider layouts.
        let label = if seg.col == Column::Spark && seg.width < label.len() as u16 {
            ""
        } else {
            label
        };
        let col_text = if Some(seg.col) == sorted_col {
            format!("{label} {direction}")
        } else {
            label.to_string()
        };
        let label_x = seg.x + seg.width.saturating_sub(col_text.len() as u16);
        painter.text(
            label_x,
            inner.y,
            &col_text,
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        );
    }
    for seg in segments.iter().take(segments.len().saturating_sub(1)) {
        let sep_x = seg.x + seg.width;
        if sep_x < inner.x + content_w {
            painter.put(sep_x, inner.y, '│', Style::default().fg(dim));
        }
    }

    // --- data rows -----------------------------------------------------------
    for row in 0..view_h {
        let item_idx = start + row as usize;
        if item_idx >= n {
            break;
        }
        let entry = &entries[item_idx];
        let p = items[entry.index];
        let is_selected = selected == Some(p.pid);
        let y = inner.y + 1 + row;
        let zebra_row = zebra && (start + row as usize) % 2 == 1;
        // Full-width row background (selection / zebra coverage).
        let (row_bg, fill_style) = if is_selected {
            (
                accent,
                Style::default()
                    .fg(bg)
                    .bg(accent)
                    .add_modifier(Modifier::BOLD),
            )
        } else if zebra_row {
            (dim_bg, Style::default().fg(fg).bg(dim_bg))
        } else {
            let bg = to_color(palette[ROLE_BG]);
            (bg, Style::default().fg(fg).bg(bg))
        };
        painter.fill(Rect::new(inner.x, y, content_w, 1), fill_style);
        for seg in &segments {
            paint_cell(
                &mut painter,
                state,
                seg,
                y,
                p,
                &query,
                cores,
                charset,
                spark_w,
                accent,
                bg,
                fg,
                row_bg,
                is_selected,
                &entry.prefix,
            );
        }
        // Separators between the data columns (over the row background).
        for seg in segments.iter().take(segments.len().saturating_sub(1)) {
            let sep_x = seg.x + seg.width;
            if sep_x < inner.x + content_w {
                painter.put(sep_x, y, '│', Style::default().fg(dim));
            }
        }
    }

    // --- right-edge scrollbar when windowed ----------------------------------
    if windowed {
        let track_x = inner.x + inner.width - 1;
        let view_h_usize = view_h as usize;
        let top = (start * view_h_usize) / n;
        let bottom = ((start + view_h_usize).min(n) * view_h_usize) / n;
        for row in 0..view_h {
            let y = inner.y + 1 + row;
            if row as usize >= top && row as usize <= bottom {
                painter.put(track_x, y, '█', Style::default().fg(accent));
            } else {
                painter.put(track_x, y, '│', Style::default().fg(dim));
            }
        }
    }
}
