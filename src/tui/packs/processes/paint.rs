//! Data-cell and search-highlight painting.

use crate::core::plugin_contract::model::ProcessInfo;
use crate::core::render::glyph::{to_color, ChartCharset};
use crate::core::render::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::processes::{command_text, user_text, Column};
use crate::tui::packs::shared::util::{
    format_bytes, gauge_gradient, truncate_chars, Painter, ROLE_DIM,
};
use ratatui::prelude::*;

use crate::tui::packs::processes::options::{format_total_cpu, Segment};

/// Paint one data cell for a row. Column text is right-aligned for the
/// numeric columns, left for Name/User/Command; the Name column handles the
/// search highlight and the spark column its per-cell glyphs.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_cell(
    painter: &mut Painter,
    state: &dyn WidgetState,
    seg: &Segment,
    y: u16,
    p: &ProcessInfo,
    query: &str,
    cores: usize,
    charset: ChartCharset,
    spark_w: u16,
    accent: Color,
    bg: Color,
    fg: Color,
    row_bg: Color,
    is_selected: bool,
    tree_prefix: &str,
) {
    match seg.col {
        Column::Pid | Column::CpuCore | Column::CpuTotal | Column::Mem => {
            let text = match seg.col {
                Column::Pid => p.pid.to_string(),
                Column::CpuCore => format!("{:.1}%", p.cpu_usage),
                Column::CpuTotal => format_total_cpu(p.cpu_usage / cores as f64),
                _ => format_bytes(p.memory),
            };
            let pad = seg.width.saturating_sub(text.len() as u16);
            let mut style = Style::default();
            if is_selected {
                style = style.fg(bg);
            } else {
                style = style.fg(fg);
            }
            painter.text(seg.x + pad, y, &text, style);
        }
        Column::User | Column::Command => {
            let text = match seg.col {
                Column::User => user_text(state, p),
                _ => command_text(p),
            };
            let mut style = Style::default();
            if is_selected {
                style = style.fg(bg);
            } else {
                style = style.fg(fg);
            }
            painter.text(seg.x, y, &truncate_chars(&text, seg.width as usize), style);
        }
        Column::Spark => {
            // The per-process cpu history, oldest → newest, as a small
            // braille spark colored by usage; no history = the dim `·`
            // placeholder (the kernel only fills after ~1 tick).
            let hist = state.process_cpu_history(p.pid);
            if hist.is_empty() {
                let style = if is_selected {
                    Style::default().fg(bg)
                } else {
                    Style::default().fg(to_color(state.theme_palette()[ROLE_DIM]))
                };
                painter.put(seg.x, y, '·', style);
            } else {
                let alert_at = state.alerts().cpu_high;
                let cells = chart::spark_cells(charset, &hist, seg.width as usize, 100.0, |v| {
                    gauge_gradient(v, alert_at)
                });
                for (i, (glyph, role)) in cells.iter().enumerate() {
                    let style = Style::default()
                        .fg(to_color(state.theme_palette()[*role]))
                        .bg(row_bg);
                    painter.put(seg.x + i as u16, y, *glyph, style);
                }
            }
        }
        Column::Name => {
            if tree_prefix.is_empty() {
                let shown = truncate_chars(&p.name, seg.width as usize);
                paint_name(
                    painter,
                    seg.x,
                    y,
                    &shown,
                    &p.name,
                    query,
                    accent,
                    bg,
                    fg,
                    is_selected,
                );
            } else {
                let prefix = truncate_chars(tree_prefix, seg.width as usize);
                let prefix_w = prefix.chars().count() as u16;
                let style = if is_selected {
                    Style::default().fg(bg)
                } else {
                    Style::default().fg(to_color(state.theme_palette()[ROLE_DIM]))
                };
                painter.text(seg.x, y, &prefix, style);
                if prefix_w < seg.width {
                    let shown = truncate_chars(&p.name, (seg.width - prefix_w) as usize);
                    paint_name(
                        painter,
                        seg.x + prefix_w,
                        y,
                        &shown,
                        &p.name,
                        query,
                        accent,
                        bg,
                        fg,
                        is_selected,
                    );
                }
            }
        }
    }
    let _ = spark_w;
}

/// Paint the Name cell with the search highlight: the query substring (case
/// folded, as the kernel filters) gets accent background + theme-bg fg (the
/// inverse on the selected row). Cells keep the row's fill style otherwise.
#[allow(clippy::too_many_arguments)]
fn paint_name(
    painter: &mut Painter,
    x: u16,
    y: u16,
    shown: &str,
    raw: &str,
    query: &str,
    accent: Color,
    bg: Color,
    fg: Color,
    is_selected: bool,
) {
    let mut highlight: Option<(usize, usize)> = None;
    if !query.is_empty() {
        let lower = raw.to_lowercase();
        let q = query.to_lowercase();
        // Multibyte guard: when case folding changed the byte length the
        // offsets would not map; skip the highlight (plain name still shows).
        if q.len() == query.len() && lower.len() == raw.len() {
            if let Some(start) = lower.find(&q) {
                highlight = Some((start, start + q.len()));
            }
        }
    }
    for (i, ch) in shown.chars().enumerate() {
        let in_match = highlight.is_some_and(|(s, e)| i >= s && i < e);
        let style = if in_match {
            if is_selected {
                Style::default()
                    .fg(accent)
                    .bg(bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
                    .fg(bg)
                    .bg(accent)
                    .add_modifier(Modifier::BOLD)
            }
        } else if is_selected {
            Style::default().fg(bg).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(fg)
        };
        painter.put(x + i as u16, y, ch, style);
    }
}
