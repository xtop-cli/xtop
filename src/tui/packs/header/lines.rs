//! Wide and narrow header line construction.

use crate::core::pack::WidgetState;
use ratatui::prelude::*;
use xtop_addon_api::model::LoadAvg;

use super::spans::{load_span, uptime_span};

#[allow(clippy::too_many_arguments)]
pub(super) fn build_lines(
    state: &dyn WidgetState,
    area: Rect,
    host_text: &str,
    host_span: Span<'static>,
    theme_span: Span<'static>,
    layout_span: Span<'static>,
    sep: Span<'static>,
    uptime: u64,
    load: &LoadAvg,
    extras: &str,
    fg: Color,
    dim: Color,
    warn_color: Color,
    palette: &[[u8; 3]; 16],
) -> Vec<Line<'static>> {
    let wide = area.width >= 80;
    if wide {
        let mut spans: Vec<Span> = vec![host_span];
        spans.push(sep.clone());
        spans.push(theme_span);
        spans.push(sep.clone());
        spans.push(layout_span);
        spans.push(sep.clone());
        spans.extend(uptime_span(uptime, fg, dim));
        spans.push(sep.clone());
        spans.extend(load_span(
            load.one,
            load.five,
            load.fifteen,
            state.logical_core_count(),
            state.alerts().cpu_high,
            palette,
            dim,
        ));
        if !extras.is_empty() {
            spans.push(sep);
            spans.push(Span::styled(
                extras.trim().to_string(),
                Style::default().fg(warn_color),
            ));
        }
        vec![Line::from(spans)]
    } else {
        // host | [layout] | Uptime …  /  Load …
        let mut first: Vec<Span> = vec![host_span];
        if !host_text.is_empty() {
            first.push(sep.clone());
            first.push(layout_span);
        }
        first.push(sep.clone());
        first.extend(uptime_span(uptime, fg, dim));
        let mut second = load_span(
            load.one,
            load.five,
            load.fifteen,
            state.logical_core_count(),
            state.alerts().cpu_high,
            palette,
            dim,
        );
        if !extras.is_empty() {
            second.push(Span::styled(
                extras.trim().to_string(),
                Style::default().fg(warn_color),
            ));
        }
        vec![Line::from(first), Line::from(second)]
    }
}
