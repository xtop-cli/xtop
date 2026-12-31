use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use ratatui::Frame;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::rate;
use super::super::Palette;
use super::render::render_section_lines;

pub(super) fn render_network_section(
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
