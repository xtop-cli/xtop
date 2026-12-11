//! Shared rows and formatting for the native `base` widget.

use std::collections::VecDeque;

use crate::core::plugin_contract::model::{CpuInfo, SystemSnapshot};
use crate::core::render::WidgetState;
use ratatui::prelude::*;

use super::Palette;

const SPARK: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

pub(super) fn memory_line(
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    colors: &Palette,
) -> Line<'static> {
    let mem = &snap.memory;
    let swap = &snap.swap;
    let mut spans = vec![
        Span::styled("MEM ", Style::default().fg(colors.dim)),
        Span::styled(
            format!(
                "{} / {} ({:.0}%)",
                human(mem.used),
                human(mem.total),
                mem.percent
            ),
            Style::default().fg(colors.level(mem.percent, state.alerts().mem_high)),
        ),
    ];
    spans.push(Span::styled(
        format!(
            "  SWAP {} / {} ({:.0}%)",
            human(swap.used),
            human(swap.total),
            swap.percent
        ),
        Style::default().fg(colors.dim),
    ));
    Line::from(spans)
}

pub(super) fn process_lines(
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

pub(super) fn average_usage(cpus: &[CpuInfo]) -> f64 {
    if cpus.is_empty() {
        return 0.0;
    }
    let total: f64 = cpus.iter().map(|cpu| cpu.usage.clamp(0.0, 100.0)).sum();
    total / cpus.len() as f64
}

pub(super) fn spark(history: &VecDeque<(f64, f64)>, width: usize) -> String {
    let width = width.min(history.len());
    history
        .iter()
        .skip(history.len().saturating_sub(width))
        .map(|(_, value)| {
            let pct = if value.is_finite() {
                value.clamp(0.0, 100.0)
            } else {
                0.0
            };
            let idx = ((pct / 100.0) * (SPARK.len() - 1) as f64).round() as usize;
            SPARK[idx.min(SPARK.len() - 1)]
        })
        .collect()
}

pub(super) fn human(bytes: u64) -> String {
    let units = ["B", "K", "M", "G", "T"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{value:.0}{}", units[unit])
    } else {
        format!("{value:.1}{}", units[unit])
    }
}

pub(super) fn rate(bytes_per_second: f64) -> String {
    format!("{}/s", human(bytes_per_second.max(0.0) as u64))
}

pub(super) fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}
