use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use xtop_addon_api::model::SystemSnapshot;

use super::super::Palette;
use super::bytes::human;

pub(crate) fn memory_line(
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
