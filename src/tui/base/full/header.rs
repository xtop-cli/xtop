use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use xtop_addon_api::model::SystemSnapshot;

use super::super::format::format_uptime;
use super::super::{sep, Palette};

pub(super) fn header_lines(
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
