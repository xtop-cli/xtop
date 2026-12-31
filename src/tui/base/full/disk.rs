use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::human;
use super::super::Palette;
use super::render::render_section_lines;

pub(super) fn render_disk_section(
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
