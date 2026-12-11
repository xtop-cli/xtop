//! CPU section: aggregate title plus the per-core usage/temp/spark rows.

use crate::core::plugin_contract::model::SystemSnapshot;
use crate::core::render::WidgetState;
use ratatui::prelude::*;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use super::format::{average_usage, spark};
use super::{section, Palette};

pub(super) fn render_cpu_section(
    f: &mut Frame,
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    area: Rect,
    colors: &Palette,
) {
    let avg = average_usage(&snap.cpus);
    let block = section(
        state,
        format!("CPU {avg:.0}% · {} cores", snap.cpus.len()),
        colors,
    );
    let inner = block.inner(area);
    f.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    let visible = (inner.height as usize).min(snap.cpus.len());
    let mut lines: Vec<Line<'static>> = snap
        .cpus
        .iter()
        .take(visible)
        .map(|cpu| {
            let usage = cpu.usage.clamp(0.0, 100.0);
            let history = state
                .cpu_history()
                .get(cpu.cpu_id)
                .map(|h| spark(h, 10))
                .unwrap_or_default();
            let temp = cpu
                .temp_c
                .map(|temp| format!(" {temp:.0}°"))
                .unwrap_or_default();
            let text = format!("C{:<3} {:>3.0}% {:<10}{temp}", cpu.cpu_id, usage, history);
            Line::from(Span::styled(
                text,
                Style::default()
                    .fg(colors.level(usage, state.alerts().cpu_high))
                    .add_modifier(Modifier::BOLD),
            ))
        })
        .collect();
    if snap.cpus.len() > visible && inner.height >= 1 {
        if lines.len() >= visible as usize && !lines.is_empty() {
            lines.pop();
        }
        lines.push(Line::from(Span::styled(
            format!("+{} more cores", snap.cpus.len() - visible),
            Style::default().fg(colors.dim),
        )));
    }
    f.render_widget(Paragraph::new(lines), inner);
}
