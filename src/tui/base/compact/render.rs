use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::{format_uptime, memory_line, process_lines};
use super::super::Palette;
use super::cpu::cpu_compact;
use super::disk::disk_compact;
use super::network::network_compact;

pub(crate) fn render_compact(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    area: Rect,
    colors: &Palette,
) {
    let mut lines = vec![
        header_compact(state, snap, colors),
        cpu_compact(state, snap, colors),
        memory_line(state, snap, colors),
        network_compact(snap, colors),
        disk_compact(state, snap, colors),
    ];
    let left = (area.height as usize).saturating_sub(lines.len());
    lines.extend(process_lines(state, area.width as usize, left, colors));
    let text = Paragraph::new(lines).style(Style::default().fg(colors.fg));
    f.render_widget(text, area);
}

fn header_compact(
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    colors: &Palette,
) -> Line<'static> {
    let sys = state.sys_info();
    let host = if sys.hostname.is_empty() {
        "xtop".to_string()
    } else {
        sys.hostname
    };
    let os = if sys.os_version.is_empty() {
        "unknown".to_string()
    } else {
        sys.os_version
    };
    let load = if snap.load_avg.one.is_finite() {
        format!("{:.2}", snap.load_avg.one)
    } else {
        "n/a".to_string()
    };
    let text = format!(
        "{host} │ {os} │ up {} │ load {load}",
        format_uptime(snap.uptime)
    );
    Line::from(Span::styled(
        text,
        Style::default().fg(colors.fg).add_modifier(Modifier::BOLD),
    ))
}
