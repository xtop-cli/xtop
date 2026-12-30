use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::average_usage;
use super::super::Palette;

pub(super) fn cpu_compact(
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    colors: &Palette,
) -> Line<'static> {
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
