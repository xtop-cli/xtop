use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use xtop_addon_api::model::CpuInfo;

use super::super::Palette;
use super::bytes::human;

pub(crate) fn process_lines(
    state: &dyn WidgetState,
    width: usize,
    max_rows: usize,
    colors: &Palette,
) -> Vec<Line<'static>> {
    if max_rows == 0 {
        return Vec::new();
    }
    let (pid_w, cpu_w) = (6, 5);
    let mem_w = if width >= 42 { 7 } else { 0 };
    let name_w = width.saturating_sub(pid_w + cpu_w + mem_w + 3).max(4);
    let accent = Style::default()
        .fg(colors.accent)
        .add_modifier(Modifier::BOLD);
    let mem_head = if mem_w > 0 {
        format!(" {:>mem_w$}", "MEM")
    } else {
        String::new()
    };
    let header = format!(
        "{:>pid_w$} {:<name_w$} {:>cpu_w$}{mem_head}",
        "PID", "NAME", "CPU%"
    );
    let mut lines = vec![Line::from(Span::styled(header, accent))];
    for proc in state.process_view().iter().take(max_rows.saturating_sub(1)) {
        let name: String = proc.name.chars().take(name_w).collect();
        let style = if state.process_selected_pid() == Some(proc.pid) {
            accent
        } else {
            Style::default().fg(colors.fg)
        };
        let mut text = format!(
            "{:>pid_w$} {:<name_w$} {:>cpu_w$}",
            proc.pid,
            name,
            format!("{:.1}", proc.cpu_usage.clamp(0.0, 999.9))
        );
        if mem_w > 0 {
            text.push_str(&format!(" {:>mem_w$}", human(proc.memory)));
        }
        lines.push(Line::from(Span::styled(text, style)));
    }
    lines
}

pub(crate) fn average_usage(cpus: &[CpuInfo]) -> f64 {
    if cpus.is_empty() {
        return 0.0;
    }
    let total: f64 = cpus.iter().map(|cpu| cpu.usage.clamp(0.0, 100.0)).sum();
    total / cpus.len() as f64
}
