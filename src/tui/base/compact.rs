//! Compact view (40x8 floor): one clipped line per section.

use crate::core::plugin_contract::model::SystemSnapshot;
use crate::core::render::WidgetState;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use super::format::{average_usage, format_uptime, human, memory_line, process_lines, rate};
use super::Palette;

pub(super) fn render_compact(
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
    let text = format!(
        "{host} │ {os} │ up {} │ load {:.2}",
        format_uptime(snap.uptime),
        snap.load_avg.one
    );
    Line::from(Span::styled(
        text,
        Style::default().fg(colors.fg).add_modifier(Modifier::BOLD),
    ))
}

fn cpu_compact(state: &dyn WidgetState, snap: &SystemSnapshot, colors: &Palette) -> Line<'static> {
    let avg = average_usage(&snap.cpus);
    let max_temp = snap
        .cpus
        .iter()
        .filter_map(|cpu| cpu.temp_c)
        .fold(0.0, f32::max);
    let mut spans = vec![
        Span::styled("CPU ", Style::default().fg(colors.dim)),
        Span::styled(
            format!("{avg:>3.0}%"),
            Style::default()
                .fg(colors.level(avg, state.alerts().cpu_high))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {}c", snap.cpus.len()),
            Style::default().fg(colors.dim),
        ),
    ];
    if max_temp > 0.0 {
        let color = if max_temp >= 80.0 {
            colors.alert
        } else if max_temp >= 60.0 {
            colors.warn
        } else {
            colors.good
        };
        spans.push(Span::styled(
            format!(" {max_temp:.0}°C"),
            Style::default().fg(color),
        ));
    }
    Line::from(spans)
}

fn network_compact(snap: &SystemSnapshot, colors: &Palette) -> Line<'static> {
    let Some(iface) = snap
        .networks
        .iter()
        .find(|n| n.name != "lo")
        .or_else(|| snap.networks.first())
    else {
        return Line::from(Span::styled("NET none", Style::default().fg(colors.dim)));
    };
    Line::from(vec![
        Span::styled("NET ", Style::default().fg(colors.dim)),
        Span::styled(iface.name.clone(), Style::default().fg(colors.fg)),
        Span::styled(
            format!(" ↓{} ↑{}", rate(iface.rx_speed), rate(iface.tx_speed)),
            Style::default().fg(colors.rx),
        ),
        Span::styled(
            iface
                .ip
                .first()
                .map(|ip| format!(" {ip}"))
                .unwrap_or_default(),
            Style::default().fg(colors.dim),
        ),
    ])
}

fn disk_compact(state: &dyn WidgetState, snap: &SystemSnapshot, colors: &Palette) -> Line<'static> {
    let Some(disk) = snap.disks.first() else {
        return Line::from(Span::styled("DISK none", Style::default().fg(colors.dim)));
    };
    Line::from(vec![
        Span::styled("DISK ", Style::default().fg(colors.dim)),
        Span::styled(disk.mount_point.clone(), Style::default().fg(colors.fg)),
        Span::styled(
            format!(
                " {} / {} ({:.0}%)",
                human(disk.used_space),
                human(disk.total_space),
                disk.percent
            ),
            Style::default().fg(colors.level(disk.percent, state.alerts().disk_high)),
        ),
    ])
}
