//! Classic ratatui chart path for the `dot`/`bar` charsets.

use crate::core::pack::glyph::{marker_for, to_color};
use crate::core::pack::WidgetState;
use crate::tui::packs::shared::chart;
use crate::tui::packs::shared::util::ROLE_DIM;
use ratatui::prelude::*;
use ratatui::widgets::{Dataset, GraphType};
use ratatui::Frame;

/// Classic ratatui chart used by the `dot`/`bar` charsets (marker_for stays
/// meaningful there); series keep their role colors.
pub(super) fn legacy_chart(
    f: &mut Frame,
    state: &dyn WidgetState,
    area: Rect,
    series: &[chart::Series],
) {
    let Some(first) = series.first() else {
        return;
    };
    let palette = state.theme_palette();
    let datasets: Vec<Dataset> = series
        .iter()
        .map(|s| {
            let color_idx = s
                .role
                .unwrap_or(crate::tui::packs::shared::util::ROLE_ALERT);
            Dataset::default()
                .marker(marker_for(state.charset("cpu")))
                .graph_type(GraphType::Line)
                .style(Style::default().fg(to_color(palette[color_idx])))
                .data(s.values)
        })
        .collect();
    let bounds = crate::tui::packs::shared::util::x_bounds(first.values);
    crate::tui::packs::shared::chart::legacy_chart(
        f,
        area,
        datasets,
        bounds,
        [0.0, 100.0],
        vec!["0%".into(), "50%".into(), "100%".into()],
        to_color(palette[ROLE_DIM]),
    );
}
