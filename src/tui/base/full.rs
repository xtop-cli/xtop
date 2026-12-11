//! Full view: header plus bordered sections.

use crate::core::plugin_contract::model::SystemSnapshot;
use crate::core::render::WidgetState;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use super::cpu::render_cpu_section;
use super::format::{format_uptime, human, memory_line, process_lines, rate};
use super::{section, sep, Palette};

pub(super) fn render_full(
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

fn header_lines(
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    colors: &Palette,
) -> Vec<Line<'static>> {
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
    let kernel = if sys.kernel.is_empty() {
        String::new()
    } else {
        format!("kernel {}", sys.kernel)
    };
    let first = vec![
        Span::styled(
            host,
            Style::default().fg(colors.fg).add_modifier(Modifier::BOLD),
        ),
        sep(colors),
        Span::styled(os, Style::default().fg(colors.fg)),
        sep(colors),
        Span::styled(kernel, Style::default().fg(colors.dim)),
    ];
    let load = format!(
        "up {} │ load {:.2} {:.2} {:.2}",
        format_uptime(snap.uptime),
        snap.load_avg.one,
        snap.load_avg.five,
        snap.load_avg.fifteen
    );
    vec![
        Line::from(first),
        Line::from(Span::styled(load, Style::default().fg(colors.dim))),
    ]
}

fn render_section_lines(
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

fn render_memory_section(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    area: Rect,
    colors: &Palette,
) {
    render_section_lines(
        f,
        state,
        area,
        "Memory / Swap",
        colors,
        vec![memory_line(state, snap, colors)],
    );
}

fn render_network_section(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    area: Rect,
    colors: &Palette,
) {
    let lines = snap.networks.iter().map(|iface| {
        let ips = if iface.ip.is_empty() {
            String::new()
        } else {
            format!("  {}", iface.ip.join(", "))
        };
        Line::from(vec![
            Span::styled(
                format!("{:<10}", iface.name),
                Style::default().fg(colors.fg),
            ),
            Span::styled(
                format!("↓ {:<10}", rate(iface.rx_speed)),
                Style::default().fg(colors.rx),
            ),
            Span::styled(
                format!("↑ {:<10}", rate(iface.tx_speed)),
                Style::default().fg(colors.tx),
            ),
            Span::styled(ips, Style::default().fg(colors.dim)),
        ])
    });
    render_section_lines(f, state, area, "Network", colors, lines.collect());
}

fn render_disk_section(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    area: Rect,
    colors: &Palette,
) {
    let alert_at = state.alerts().disk_high;
    let lines = snap.disks.iter().map(|disk| {
        Line::from(vec![
            Span::styled(
                format!("{:<14}", disk.mount_point),
                Style::default().fg(colors.fg),
            ),
            Span::styled(
                format!(
                    "{} / {} ({:.0}%)",
                    human(disk.used_space),
                    human(disk.total_space),
                    disk.percent
                ),
                Style::default().fg(colors.level(disk.percent, alert_at)),
            ),
        ])
    });
    render_section_lines(f, state, area, "Disks", colors, lines.collect());
}

fn render_process_section(f: &mut Frame, state: &dyn WidgetState, area: Rect, colors: &Palette) {
    let block = section(
        state,
        format!("Processes ({})", state.process_sort_label()),
        colors,
    );
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    let lines = process_lines(state, inner.width as usize, inner.height as usize, colors);
    f.render_widget(Paragraph::new(lines), inner);
}
