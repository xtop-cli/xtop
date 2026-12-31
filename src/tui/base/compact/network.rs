use ratatui::prelude::*;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::rate;
use super::super::Palette;

pub(super) fn network_compact(snap: &SystemSnapshot, colors: &Palette) -> Line<'static> {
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
