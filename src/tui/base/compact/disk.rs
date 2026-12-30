use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::human;
use super::super::Palette;

pub(super) fn disk_compact(
    state: &dyn WidgetState,
    snap: &SystemSnapshot,
    colors: &Palette,
) -> Line<'static> {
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
