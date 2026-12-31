use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use super::super::cpu::render_cpu_section;
use super::super::{section, Palette};
use super::disk::render_disk_section;
use super::header::header_lines;
use super::memory::render_memory_section;
use super::network::render_network_section;
use super::process::render_process_section;

pub(crate) fn render_full(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    area: Rect,
    colors: &Palette,
) {
    let header_h = 2.min(area.height);
    let header_area = Rect {
        height: header_h,
        ..area
    };
    let body = Rect {
        y: area.y + header_h,
        height: area.height - header_h,
        ..area
    };
    f.render_widget(
        Paragraph::new(header_lines(state, snap, colors)),
        header_area,
    );

    let cpu_h = (snap.cpus.len() as u16 + 2)
        .min(body.height.saturating_sub(11))
        .max(3)
        .min(body.height);
    let chunks = Layout::vertical([
        Constraint::Length(cpu_h),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Length(3),
        Constraint::Min(0),
    ])
    .split(body);

    render_cpu_section(f, state, snap, chunks[0], colors);
    render_memory_section(f, state, snap, chunks[1], colors);
    render_network_section(f, state, snap, chunks[2], colors);
    render_disk_section(f, state, snap, chunks[3], colors);
    render_process_section(f, state, chunks[4], colors);
}

pub(super) fn render_section_lines(
    f: &mut Frame,
    state: &dyn WidgetState,
    area: Rect,
    title: impl Into<String>,
    colors: &Palette,
    lines: Vec<Line<'static>>,
) {
    let block = section(state, title, colors);
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    let lines: Vec<Line<'static>> = lines.into_iter().take(inner.height as usize).collect();
    f.render_widget(Paragraph::new(lines), inner);
}
