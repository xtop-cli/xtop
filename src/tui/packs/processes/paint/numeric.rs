//! Numeric data cells.

use crate::tui::packs::shared::processes::Column;
use crate::tui::packs::shared::util::{format_bytes, Painter};
use ratatui::prelude::*;
use xtop_addon_api::model::ProcessInfo;

use crate::tui::packs::processes::options::{format_total_cpu, Segment};

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_numeric(
    painter: &mut Painter,
    seg: &Segment,
    y: u16,
    p: &ProcessInfo,
    cores: usize,
    bg: Color,
    fg: Color,
    is_selected: bool,
) {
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
