//! Uptime and load-average header spans.

use crate::core::pack::glyph::to_color;
use crate::tui::packs::shared::util::{format_uptime, gauge_gradient};
use ratatui::prelude::*;

pub(super) fn uptime_span(uptime: u64, fg: Color, dim: Color) -> Vec<Span<'static>> {
    vec![
        Span::styled("Uptime: ", Style::default().fg(dim)),
        Span::styled(format_uptime(uptime), Style::default().fg(fg)),
    ]
}

#[allow(clippy::too_many_arguments)]
pub(super) fn load_span(
    one: f64,
    five: f64,
    fifteen: f64,
    cores: usize,
    alert_at: f64,
    palette: &[[u8; 3]; 16],
    dim: Color,
) -> Vec<Span<'static>> {
    let cores = cores.max(1) as f64;
    let mut v = vec![Span::styled("Load: ", Style::default().fg(dim))];
    if ![one, five, fifteen].iter().all(|val| val.is_finite()) {
        v.push(Span::styled("n/a", Style::default().fg(dim)));
        return v;
    }
    for (i, val) in [one, five, fifteen].iter().enumerate() {
        if i > 0 {
            v.push(Span::raw(" "));
        }
        let pct = val / cores * 100.0;
        let role = gauge_gradient(pct, alert_at);
        v.push(Span::styled(
            format!("{val:.2}"),
            Style::default().fg(to_color(palette[role])),
        ));
    }
    v
}
